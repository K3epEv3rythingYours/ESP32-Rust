use crate::types::{CSIFrame, DetectedActivity, MLDetectionResult};
use crate::ml::models::ModelType;
use crate::ml::inference::InferenceEngine;
use crate::ml::{extract_features, normalize_features};
use std::path::Path;

pub struct ActivityDetector {
    #[cfg(feature = "ml")]
    engine: Option<InferenceEngine>,
    model_type: ModelType,
    confidence_threshold: f32,
}

impl ActivityDetector {
    pub fn new(model_type: ModelType) -> Self {
        Self {
            #[cfg(feature = "ml")]
            engine: None,
            model_type,
            confidence_threshold: 0.7,
        }
    }

    #[cfg(feature = "ml")]
    pub fn load_model<P: AsRef<Path>>(&mut self, model_path: P) -> Result<(), Box<dyn std::error::Error>> {
        self.engine = Some(InferenceEngine::new(model_path, self.model_type)?);
        Ok(())
    }

    #[cfg(not(feature = "ml"))]
    pub fn load_model<P: AsRef<Path>>(&mut self, _model_path: P) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }

    pub fn set_confidence_threshold(&mut self, threshold: f32) {
        self.confidence_threshold = threshold.clamp(0.0, 1.0);
    }

    pub fn detect(&self, frames: &[CSIFrame]) -> Option<MLDetectionResult> {
        if frames.is_empty() {
            return None;
        }

        // Extract and normalize features
        let features = extract_features(frames);
        let normalized = normalize_features(&features);

        #[cfg(feature = "ml")]
        {
            // Run ML inference if engine is loaded
            if let Some(engine) = &self.engine {
                if let Ok(logits) = engine.infer(&normalized) {
                    let probabilities = InferenceEngine::softmax(&logits);
                    let predicted_class = InferenceEngine::argmax(&probabilities);
                    let confidence = probabilities[predicted_class];

                    if confidence >= self.confidence_threshold {
                        let activity = match predicted_class {
                            0 => DetectedActivity::StandingStill,
                            1 => DetectedActivity::Walking,
                            2 => DetectedActivity::Running,
                            3 => DetectedActivity::Falling,
                            4 => DetectedActivity::Sitting,
                            5 => DetectedActivity::Gesturing,
                            _ => DetectedActivity::Unknown,
                        };

                        return Some(MLDetectionResult {
                            activity,
                            confidence,
                            inference_time_ms: 5.0, // Placeholder
                        });
                    }
                }
            }
        }

        // Fallback to heuristic detection
        self.heuristic_detection(frames)
    }

    /// Heuristic-based activity detection (fallback when ML is disabled)
    fn heuristic_detection(&self, frames: &[CSIFrame]) -> Option<MLDetectionResult> {
        if frames.len() < 10 {
            return None;
        }

        // Calculate variance of amplitude across recent frames
        let recent_frames = &frames[frames.len().saturating_sub(50)..];
        let variances: Vec<f32> = (0..64).map(|sc_idx| {
            let amplitudes: Vec<f32> = recent_frames.iter()
                .filter_map(|f| f.subcarriers.get(sc_idx).map(|sc| sc.amplitude))
                .collect();

            if amplitudes.is_empty() {
                return 0.0;
            }

            let mean = amplitudes.iter().sum::<f32>() / amplitudes.len() as f32;
            amplitudes.iter()
                .map(|&a| (a - mean).powi(2))
                .sum::<f32>() / amplitudes.len() as f32
        }).collect();

        let avg_variance = variances.iter().sum::<f32>() / variances.len() as f32;

        // Detect activity based on variance thresholds
        let (activity, confidence) = match self.model_type {
            ModelType::Stillness => {
                if avg_variance < 0.01 {
                    (DetectedActivity::StandingStill, 0.85)
                } else {
                    (DetectedActivity::Walking, 0.75)
                }
            }
            ModelType::Walking => {
                if avg_variance > 0.1 && avg_variance < 0.5 {
                    (DetectedActivity::Walking, 0.80)
                } else if avg_variance > 0.5 {
                    (DetectedActivity::Running, 0.75)
                } else {
                    (DetectedActivity::StandingStill, 0.90)
                }
            }
            ModelType::Fall => {
                if avg_variance > 1.0 {
                    (DetectedActivity::Falling, 0.70)
                } else {
                    (DetectedActivity::StandingStill, 0.95)
                }
            }
            ModelType::HeadShake => {
                // Look for periodic variance patterns
                if avg_variance > 0.05 && avg_variance < 0.2 {
                    (DetectedActivity::Gesturing, 0.75)
                } else {
                    (DetectedActivity::StandingStill, 0.85)
                }
            }
            ModelType::Gesture => {
                if avg_variance > 0.3 {
                    (DetectedActivity::Gesturing, 0.70)
                } else {
                    (DetectedActivity::StandingStill, 0.90)
                }
            }
            ModelType::ReID | ModelType::RGANet => {
                (DetectedActivity::Unknown, 0.60)
            }
        };

        Some(MLDetectionResult {
            activity,
            confidence,
            inference_time_ms: 1.0, // Heuristic is fast
        })
    }

    /// Detect breathing rate from CSI data (in breaths per minute)
    pub fn detect_breathing_rate(&self, frames: &[CSIFrame]) -> Option<f32> {
        if frames.len() < 100 {
            return None;
        }

        // Use phase information from specific subcarriers
        let mut phase_signal: Vec<f32> = Vec::new();

        for frame in frames {
            if let Some(sc) = frame.subcarriers.get(32) { // Middle subcarrier
                phase_signal.push(sc.phase);
            }
        }

        if phase_signal.is_empty() {
            return None;
        }

        // Simple peak detection for breathing rate (8-30 bpm range)
        let peaks = self.detect_peaks(&phase_signal, 0.1);
        let time_span_seconds = frames.len() as f32 / 100.0; // Assuming 100 Hz
        let breathing_rate = (peaks as f32 / time_span_seconds) * 60.0;

        // Validate breathing rate is in physiological range
        if (8.0..=30.0).contains(&breathing_rate) {
            Some(breathing_rate)
        } else {
            None
        }
    }

    /// Detect heart rate from CSI data (in beats per minute)
    pub fn detect_heart_rate(&self, frames: &[CSIFrame]) -> Option<f32> {
        if frames.len() < 200 {
            return None;
        }

        // Heart rate detection requires higher resolution
        let mut amplitude_signal: Vec<f32> = Vec::new();

        for frame in frames {
            let avg_amplitude: f32 = frame.subcarriers.iter()
                .map(|sc| sc.amplitude)
                .sum::<f32>() / frame.subcarriers.len() as f32;
            amplitude_signal.push(avg_amplitude);
        }

        // Apply bandpass filter for heart rate (40-180 bpm -> 0.67-3 Hz)
        let filtered = self.simple_bandpass(&amplitude_signal, 0.67, 3.0, 100.0);

        let peaks = self.detect_peaks(&filtered, 0.05);
        let time_span_seconds = frames.len() as f32 / 100.0;
        let heart_rate = (peaks as f32 / time_span_seconds) * 60.0;

        // Validate heart rate is in physiological range
        if (40.0..=180.0).contains(&heart_rate) {
            Some(heart_rate)
        } else {
            None
        }
    }

    /// Simple peak detection
    fn detect_peaks(&self, signal: &[f32], threshold: f32) -> usize {
        let mut peaks = 0;
        for i in 1..signal.len() - 1 {
            if signal[i] > signal[i - 1]
                && signal[i] > signal[i + 1]
                && signal[i] > threshold {
                peaks += 1;
            }
        }
        peaks
    }

    /// Simple bandpass filter implementation
    fn simple_bandpass(&self, signal: &[f32], low_freq: f32, high_freq: f32, sample_rate: f32) -> Vec<f32> {
        // Placeholder: proper implementation would use FFT or IIR filter
        // For now, just return smoothed signal
        let window_size = (sample_rate / high_freq) as usize;
        signal.windows(window_size)
            .map(|w| w.iter().sum::<f32>() / window_size as f32)
            .collect()
    }

    pub fn model_type(&self) -> ModelType {
        self.model_type
    }

    pub fn confidence_threshold(&self) -> f32 {
        self.confidence_threshold
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detector_creation() {
        let detector = ActivityDetector::new(ModelType::Walking);
        assert_eq!(detector.model_type(), ModelType::Walking);
        assert_eq!(detector.confidence_threshold(), 0.7);
    }

    #[test]
    fn test_set_threshold() {
        let mut detector = ActivityDetector::new(ModelType::Fall);
        detector.set_confidence_threshold(0.9);
        assert_eq!(detector.confidence_threshold(), 0.9);
    }
}
