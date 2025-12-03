use crate::types::CSIFrame;

/// Kalman filter state
pub struct KalmanState {
    estimate: f32,
    error_covariance: f32,
    process_noise: f32,
    measurement_noise: f32,
}

impl Default for KalmanState {
    fn default() -> Self {
        Self {
            estimate: 0.0,
            error_covariance: 1.0,
            process_noise: 0.01,
            measurement_noise: 0.1,
        }
    }
}

impl KalmanState {
    pub fn update(&mut self, measurement: f32) -> f32 {
        // Prediction step
        let predicted_estimate = self.estimate;
        let predicted_error = self.error_covariance + self.process_noise;

        // Update step
        let kalman_gain = predicted_error / (predicted_error + self.measurement_noise);
        self.estimate = predicted_estimate + kalman_gain * (measurement - predicted_estimate);
        self.error_covariance = (1.0 - kalman_gain) * predicted_error;

        self.estimate
    }
}

/// Apply Kalman filter to CSI frame
pub fn filter(frame: CSIFrame) -> CSIFrame {
    let mut filtered = frame;
    let mut kalman = KalmanState::default();

    for sc in &mut filtered.subcarriers {
        sc.amplitude = kalman.update(sc.amplitude);
    }

    filtered
}
