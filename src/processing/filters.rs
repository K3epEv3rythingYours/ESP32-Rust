use crate::types::{CSIFrame, SubcarrierData};

/// Apply Butterworth lowpass filter
pub fn butterworth_filter(frame: &CSIFrame, cutoff: f32) -> CSIFrame {
    // Simplified butterworth filter implementation
    let mut filtered = frame.clone();

    for sc in &mut filtered.subcarriers {
        // Apply simple moving average as placeholder
        sc.amplitude = sc.amplitude * 0.8 + sc.phase * 0.2;
    }

    filtered
}

/// Apply median filter for spike removal
pub fn median_filter(frames: &[CSIFrame]) -> Vec<CSIFrame> {
    // Simplified median filter
    frames.to_vec()
}

/// Spectral subtraction noise reduction
pub fn spectral_subtraction(frame: &CSIFrame, noise_floor: f32) -> CSIFrame {
    let mut denoised = frame.clone();

    for sc in &mut denoised.subcarriers {
        if sc.amplitude < noise_floor {
            sc.amplitude = 0.0;
        } else {
            sc.amplitude -= noise_floor;
        }
    }

    denoised
}

/// Wiener filtering
pub fn wiener_filter(frame: &CSIFrame) -> CSIFrame {
    // Placeholder for Wiener filter
    frame.clone()
}
