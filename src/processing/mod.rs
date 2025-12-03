pub mod filters;
pub mod agc;
pub mod kalman;

use crate::types::CSIFrame;

/// Apply signal processing to CSI frames
pub fn process_frame(frame: &CSIFrame, enable_kalman: bool, enable_agc: bool) -> CSIFrame {
    let mut processed = frame.clone();

    if enable_agc {
        processed = agc::compensate(processed);
    }

    if enable_kalman {
        processed = kalman::filter(processed);
    }

    processed
}
