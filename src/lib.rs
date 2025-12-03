pub mod types;
pub mod app;
pub mod serial;
pub mod ui;
pub mod processing;
pub mod ml;
pub mod export;
pub mod test_generator;

pub use app::App;
pub use types::{CSIFrame, Tab, Bandwidth, SubcarrierData, DeviceStatus, DetectedActivity, SignalConfig};

/// Version information
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_NAME: &str = "ESP32 CSI TUI";

/// Default configuration values
pub mod defaults {
    pub const RING_BUFFER_SIZE: usize = 10_000;
    pub const SERIAL_BAUD_RATE: u32 = 115_200;
    pub const TARGET_FPS: u64 = 60;
    pub const POLL_INTERVAL_MS: u64 = 16; // ~60 FPS
    pub const DEFAULT_MODELS_DIR: &str = "./models";
    pub const DEFAULT_EXPORT_DIR: &str = "./exports";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert!(!VERSION.is_empty());
    }

    #[test]
    fn test_app_creation() {
        let app = App::new();
        assert_eq!(app.current_tab(), Tab::Dashboard);
    }
}
