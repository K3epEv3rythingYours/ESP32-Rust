use chrono::{DateTime, Utc};
use num_complex::Complex32;
use serde::{Deserialize, Serialize};

/// CSI Frame received from ESP32
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CSIFrame {
    pub timestamp: DateTime<Utc>,
    pub mac_address: [u8; 6],
    pub rssi: i8,
    pub channel: u8,
    pub bandwidth: Bandwidth,
    pub subcarriers: Vec<SubcarrierData>,
}

/// Subcarrier CSI data (amplitude and phase)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubcarrierData {
    pub index: u16,
    pub amplitude: f32,
    pub phase: f32,
    pub complex: Complex32,
}

/// WiFi Bandwidth
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Bandwidth {
    BW20MHz,
    BW40MHz,
    BW80MHz,
}

impl Bandwidth {
    pub fn subcarrier_count(&self) -> usize {
        match self {
            Bandwidth::BW20MHz => 64,
            Bandwidth::BW40MHz => 128,
            Bandwidth::BW80MHz => 256,
        }
    }
}

/// Application state for different tabs - 10 total tabs (removed fake data tabs)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    Constellation,
    Waterfall3D,
    PhaseAnalysis,
    SubcarrierControl,
    MLDetection,
    SignalProcessing,
    NetworkAnalysis,
    RoomVision,
    PilotAnalysis,
}

impl Tab {
    pub fn name(&self) -> &'static str {
        match self {
            Tab::Dashboard => "F1. Dashboard",
            Tab::Constellation => "F2. Constellation",
            Tab::Waterfall3D => "F3. 3D Waterfall",
            Tab::PhaseAnalysis => "F4. Phase",
            Tab::SubcarrierControl => "F5. Subcarrier",
            Tab::MLDetection => "F6. ML Detection",
            Tab::SignalProcessing => "F7. Signal",
            Tab::NetworkAnalysis => "F8. Network",
            Tab::RoomVision => "F9. Room Vision",
            Tab::PilotAnalysis => "F10. Pilot Analysis",
        }
    }

    pub fn all() -> Vec<Tab> {
        vec![
            Tab::Dashboard,
            Tab::Constellation,
            Tab::Waterfall3D,
            Tab::PhaseAnalysis,
            Tab::SubcarrierControl,
            Tab::MLDetection,
            Tab::SignalProcessing,
            Tab::NetworkAnalysis,
            Tab::RoomVision,
            Tab::PilotAnalysis,
        ]
    }

    pub fn from_key(key: char) -> Option<Tab> {
        match key {
            '1' => Some(Tab::Dashboard),
            '2' => Some(Tab::Constellation),
            '3' => Some(Tab::Waterfall3D),
            '4' => Some(Tab::PhaseAnalysis),
            '5' => Some(Tab::SubcarrierControl),
            '6' => Some(Tab::MLDetection),
            '7' => Some(Tab::SignalProcessing),
            '8' => Some(Tab::NetworkAnalysis),
            '9' => Some(Tab::RoomVision),
            '0' => Some(Tab::PilotAnalysis),
            _ => None,
        }
    }
}

/// Device connection status
#[derive(Debug, Clone)]
pub struct DeviceStatus {
    pub connected: bool,
    pub port: String,
    pub model: String,
    pub firmware_version: String,
    pub baud_rate: u32,
    pub frames_received: u64,
    pub frames_per_second: f32,
    pub error_rate: f32,
}

impl Default for DeviceStatus {
    fn default() -> Self {
        Self {
            connected: false,
            port: String::from("Not connected"),
            model: String::from("Unknown"),
            firmware_version: String::from("Unknown"),
            baud_rate: 115200,
            frames_received: 0,
            frames_per_second: 0.0,
            error_rate: 0.0,
        }
    }
}

/// Activity detection result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DetectedActivity {
    StandingStill,
    Walking,
    Running,
    Falling,
    Sitting,
    Gesturing,
    Unknown,
}

impl DetectedActivity {
    pub fn name(&self) -> &'static str {
        match self {
            DetectedActivity::StandingStill => "Standing Still",
            DetectedActivity::Walking => "Walking",
            DetectedActivity::Running => "Running",
            DetectedActivity::Falling => "Falling",
            DetectedActivity::Sitting => "Sitting",
            DetectedActivity::Gesturing => "Gesturing",
            DetectedActivity::Unknown => "Unknown",
        }
    }
}

/// ML detection result
#[derive(Debug, Clone)]
pub struct MLDetectionResult {
    pub activity: DetectedActivity,
    pub confidence: f32,
    pub inference_time_ms: f32,
}

/// Signal processing configuration
#[derive(Debug, Clone)]
pub struct SignalConfig {
    pub kalman_enabled: bool,
    pub agc_compensation: bool,
    pub butterworth_cutoff: f32,
    pub noise_floor_dbm: f32,
    pub median_filter_size: usize,
    pub wiener_filter_enabled: bool,
}

impl Default for SignalConfig {
    fn default() -> Self {
        Self {
            kalman_enabled: false,
            agc_compensation: false,
            butterworth_cutoff: 10.0,
            noise_floor_dbm: -90.0,
            median_filter_size: 5,
            wiener_filter_enabled: false,
        }
    }
}

/// Room occupancy information
#[derive(Debug, Clone)]
pub struct RoomOccupancy {
    pub people_count: usize,
    pub zones: Vec<OccupancyZone>,
    pub heatmap: Vec<Vec<f32>>,
    pub movement_trails: Vec<MovementTrail>,
}

#[derive(Debug, Clone)]
pub struct OccupancyZone {
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub occupancy_count: usize,
    pub activity: DetectedActivity,
}

#[derive(Debug, Clone)]
pub struct MovementTrail {
    pub person_id: usize,
    pub points: Vec<(f32, f32, DateTime<Utc>)>,
}

/// Vital signs measurements
#[derive(Debug, Clone)]
pub struct VitalSigns {
    pub breathing_rate: Option<f32>, // breaths per minute
    pub heart_rate: Option<f32>,      // beats per minute
    pub heart_rate_variability: Option<f32>,
    pub sleep_stage: SleepStage,
    pub stress_level: f32, // 0-100
}

#[derive(Debug, Clone, Copy)]
pub enum SleepStage {
    Awake,
    LightSleep,
    DeepSleep,
    RemSleep,
    Unknown,
}

/// Pilot subcarrier information
#[derive(Debug, Clone)]
pub struct PilotData {
    pub subcarrier_indices: Vec<i16>, // e.g., [-21, -7, 7, 21]
    pub amplitudes: Vec<f32>,
    pub phases: Vec<f32>,
    pub cfo_estimate: f32, // Carrier Frequency Offset
    pub sfo_estimate: f32, // Sampling Frequency Offset
}

/// Export configuration
#[derive(Debug, Clone)]
pub struct ExportConfig {
    pub format: ExportFormat,
    pub time_range: Option<(DateTime<Utc>, DateTime<Utc>)>,
    pub subcarrier_selection: SubcarrierSelection,
    pub sampling_rate: SamplingRate,
    pub include_metadata: bool,
    pub compression: CompressionLevel,
}

#[derive(Debug, Clone, Copy)]
pub enum ExportFormat {
    CSV,
    RRD,
    HDF5,
    Parquet,
    JSON,
    MATLAB,
    NumPy,
}

#[derive(Debug, Clone)]
pub enum SubcarrierSelection {
    All,
    Specific(Vec<u16>),
    Range(u16, u16),
}

#[derive(Debug, Clone, Copy)]
pub enum SamplingRate {
    Full,
    Decimated(usize), // 1:N decimation
}

#[derive(Debug, Clone, Copy)]
pub enum CompressionLevel {
    None,
    Fast,
    Best,
}

/// ML Model configuration
#[derive(Debug, Clone)]
pub struct MLModel {
    pub name: String,
    pub model_type: ModelType,
    pub accuracy: f32,
    pub fps: f32,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum ModelType {
    ReID,
    RGANet,
    WiFiID,
    Ensemble,
    Custom,
}

/// Network analysis data
#[derive(Debug, Clone)]
pub struct NetworkAnalysis {
    pub channel_utilization: f32,
    pub interference_level: f32,
    pub access_points: Vec<AccessPoint>,
    pub snr_per_subcarrier: Vec<f32>,
    pub multipath_components: Vec<MultipathComponent>,
}

#[derive(Debug, Clone)]
pub struct AccessPoint {
    pub ssid: String,
    pub bssid: [u8; 6],
    pub channel: u8,
    pub rssi: i8,
}

#[derive(Debug, Clone)]
pub struct MultipathComponent {
    pub delay_ns: f32,
    pub amplitude: f32,
    pub phase: f32,
}

/// AGC (Automatic Gain Control) state
#[derive(Debug, Clone)]
pub struct AGCState {
    pub active: bool,
    pub gain_db: f32,
    pub trigger_threshold_dbm: f32,
    pub gain_history: Vec<(DateTime<Utc>, f32)>,
    pub compensation_strength: f32, // 0-100%
}
