pub mod inference;
pub mod models;
pub mod detectors;

use crate::types::{CSIFrame, MLDetectionResult};

// Always export ModelType since it's used in UI code
pub use models::ModelType;

#[cfg(feature = "ml")]
pub use inference::InferenceEngine;
#[cfg(feature = "ml")]
pub use models::ModelManager;
#[cfg(feature = "ml")]
pub use detectors::ActivityDetector;

/// Run ML inference on CSI data
#[cfg(feature = "ml")]
pub fn detect_activity(frames: &[CSIFrame], model_type: ModelType) -> Option<MLDetectionResult> {
    let detector = ActivityDetector::new(model_type);
    detector.detect(frames)
}

/// Fallback when ML feature is disabled
#[cfg(not(feature = "ml"))]
pub fn detect_activity(frames: &[CSIFrame], model_type: ModelType) -> Option<MLDetectionResult> {
    // Use heuristic detection when ML is disabled
    let detector = detectors::ActivityDetector::new(model_type);
    detector.detect(frames)
}

/// Extract features from CSI frames for ML input
pub fn extract_features(frames: &[CSIFrame]) -> Vec<f32> {
    let mut features = Vec::new();

    for frame in frames {
        // Extract amplitude features
        for sc in &frame.subcarriers {
            features.push(sc.amplitude);
        }

        // Extract phase features
        for sc in &frame.subcarriers {
            features.push(sc.phase);
        }

        // Add RSSI as feature
        features.push(frame.rssi as f32);
    }

    features
}

/// Normalize features for ML model input
pub fn normalize_features(features: &[f32]) -> Vec<f32> {
    if features.is_empty() {
        return vec![];
    }

    // Calculate mean and std
    let mean: f32 = features.iter().sum::<f32>() / features.len() as f32;
    let variance: f32 = features.iter()
        .map(|x| (x - mean).powi(2))
        .sum::<f32>() / features.len() as f32;
    let std = variance.sqrt();

    // Z-score normalization
    features.iter()
        .map(|x| if std > 0.0 { (x - mean) / std } else { 0.0 })
        .collect()
}
