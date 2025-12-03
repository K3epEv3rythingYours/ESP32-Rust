use crate::types::{CSIFrame, DeviceStatus, SignalConfig, Tab};
use ringbuffer::{AllocRingBuffer, RingBuffer};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

/// Main application state
pub struct App {
    pub current_tab: Tab,
    pub device_status: Arc<Mutex<DeviceStatus>>,
    pub csi_buffer: Arc<Mutex<AllocRingBuffer<CSIFrame>>>,
    pub signal_config: SignalConfig,
    pub paused: bool,
    pub should_quit: bool,
    pub export_status: Option<String>,
    pub streaming_enabled: bool,
    pub streaming_tx: Option<mpsc::Sender<CSIFrame>>,
    pub streaming_status: Option<String>,
}

impl App {
    pub fn new() -> Self {
        let mut app = Self {
            current_tab: Tab::Dashboard,
            device_status: Arc::new(Mutex::new(DeviceStatus::default())),
            csi_buffer: Arc::new(Mutex::new(AllocRingBuffer::new(10000))),
            signal_config: SignalConfig::default(),
            paused: false,
            should_quit: false,
            export_status: None,
            streaming_enabled: false,
            streaming_tx: None,
            streaming_status: None,
        };
        
        // Auto-start Rerun streaming
        #[cfg(feature = "streaming")]
        {
            app.toggle_streaming();
        }
        
        app
    }

    pub fn next_tab(&mut self) {
        let tabs = Tab::all();
        let current_index = tabs.iter().position(|&t| t == self.current_tab).unwrap();
        self.current_tab = tabs[(current_index + 1) % tabs.len()];
    }

    pub fn previous_tab(&mut self) {
        let tabs = Tab::all();
        let current_index = tabs.iter().position(|&t| t == self.current_tab).unwrap();
        self.current_tab = tabs[(current_index + tabs.len() - 1) % tabs.len()];
    }

    pub fn select_tab(&mut self, index: usize) {
        let tabs = Tab::all();
        if index < tabs.len() {
            self.current_tab = tabs[index];
        }
    }

    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn add_frame(&self, frame: CSIFrame) {
        if !self.paused {
            // Add to buffer for display
            if let Ok(mut buffer) = self.csi_buffer.lock() {
                buffer.push(frame.clone());
            }

            // Send to streaming if enabled
            if self.streaming_enabled {
                if let Some(tx) = &self.streaming_tx {
                    let _ = tx.try_send(frame);
                }
            }
        }
    }

    pub fn toggle_streaming(&mut self) -> bool {
        self.streaming_enabled = !self.streaming_enabled;

        #[cfg(feature = "streaming")]
        {
            if self.streaming_enabled {
                // Create channel for streaming
                let (tx, rx) = mpsc::channel(100);
                self.streaming_tx = Some(tx);

                // Spawn streaming task
                let app_name = "ESP32-CSI-Live".to_string();
                tokio::spawn(async move {
                    println!("[Rerun] Initializing streaming...");
                    match crate::export::stream::streaming_task(rx, app_name).await {
                        Ok(_) => println!("[Rerun] Streaming task completed"),
                        Err(e) => eprintln!("[Rerun] Streaming task error: {}", e),
                    }
                });

                self.streaming_status = Some("Rerun streaming started".to_string());
                println!("[Rerun] Streaming enabled - connect viewer to http://127.0.0.1:9876");
            } else {
                // Stop streaming by dropping the sender
                self.streaming_tx = None;
                self.streaming_status = Some("Rerun streaming stopped".to_string());
                println!("[Rerun] Streaming disabled");
            }
        }

        #[cfg(not(feature = "streaming"))]
        {
            self.streaming_status = Some("Streaming feature not enabled".to_string());
        }

        self.streaming_enabled
    }
}
