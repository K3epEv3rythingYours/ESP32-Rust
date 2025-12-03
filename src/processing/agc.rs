use crate::types::CSIFrame;

/// AGC compensation
pub fn compensate(frame: CSIFrame) -> CSIFrame {
    // Detect AGC triggers and apply inverse gain correction
    let mut compensated = frame;

    // Calculate average power
    let avg_power: f32 = compensated.subcarriers.iter()
        .map(|sc| sc.amplitude.powi(2))
        .sum::<f32>() / compensated.subcarriers.len() as f32;

    // Normalize based on average power
    let gain_correction = (1.0 / avg_power.sqrt()).min(2.0).max(0.5);

    for sc in &mut compensated.subcarriers {
        sc.amplitude *= gain_correction;
    }

    compensated
}

/// Detect AGC trigger events
pub fn detect_agc_trigger(frames: &[CSIFrame]) -> bool {
    if frames.len() < 2 {
        return false;
    }

    // Detect sudden power jumps indicating AGC activation
    let last_power: f32 = frames.last().unwrap().subcarriers.iter()
        .map(|sc| sc.amplitude.powi(2))
        .sum::<f32>();

    let prev_power: f32 = frames[frames.len() - 2].subcarriers.iter()
        .map(|sc| sc.amplitude.powi(2))
        .sum::<f32>();

    (last_power / prev_power - 1.0).abs() > 0.3 // 30% change threshold
}
