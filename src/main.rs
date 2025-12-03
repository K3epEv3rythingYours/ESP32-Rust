use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers, MouseEventKind, MouseButton},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use log::info;
use ratatui::{backend::CrosstermBackend, Terminal};
use ringbuffer::RingBuffer;
use std::io;
use std::time::Duration;
use tokio::sync::mpsc;

mod app;
mod serial;
mod types;
mod ui;
mod processing;
mod ml;
mod export;

use app::App;
use serial::SerialManager;
use types::CSIFrame;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logger
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    info!("Starting ESP32 CSI TUI Application");

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app
    let mut app = App::new();

    // Create channels for CSI data
    let (tx, mut rx) = mpsc::channel::<CSIFrame>(1000);

    // Spawn serial reader task
    let serial_handle = tokio::spawn(async move {
        let mut serial = SerialManager::new(tx);
        let mut connected = false;

        // Try to connect to COM4 first, then auto-detect
        if serial.connect("COM4", 115200).is_err() {
            // If COM4 fails, try auto-detect
            if let Ok(ports) = SerialManager::list_ports() {
                for port in ports {
                    info!("Trying port: {}", port.port_name);
                    if serial.connect(&port.port_name, 115200).is_ok() {
                        info!("Connected to: {}", port.port_name);
                        connected = true;
                        break;
                    }
                }
            }
        } else {
            info!("Connected to COM4");
            connected = true;
        }

        if !connected {
            info!("No serial port found, will keep trying...");
        }

        loop {
            if connected {
                if let Err(e) = serial.read_frames().await {
                    log::debug!("Serial read error: {}", e);
                }
            } else {
                // Try to reconnect every 5 seconds
                tokio::time::sleep(Duration::from_secs(5)).await;
                if serial.connect("COM4", 115200).is_ok() {
                    info!("Reconnected to COM4");
                    connected = true;
                }
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });

    // Main event loop
    let res = run_app(&mut terminal, &mut app, &mut rx).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    // Cleanup
    serial_handle.abort();

    if let Err(err) = res {
        println!("Error: {:?}", err);
    }

    Ok(())
}

async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    rx: &mut mpsc::Receiver<CSIFrame>,
) -> Result<()> {
    use std::time::Instant;

    let mut last_draw = Instant::now();
    let target_fps = 30; // Reduce to 30 FPS for smoother performance
    let frame_duration = Duration::from_millis(1000 / target_fps);
    let mut needs_redraw = true; // Initial draw

    loop {
        // Only draw UI if needed or enough time has passed
        let now = Instant::now();
        if needs_redraw && now.duration_since(last_draw) >= frame_duration {
            terminal.draw(|f| ui::draw(f, app))?;
            last_draw = now;
            needs_redraw = false;
        }

        // Handle events with longer timeout to reduce CPU usage
        if event::poll(Duration::from_millis(50))? {
            needs_redraw = true; // User input requires redraw
            match event::read()? {
                Event::Key(key) => {
                    match key.code {
                        // Quit shortcuts
                        KeyCode::Char('q') | KeyCode::Char('Q') => {
                            if key.modifiers.contains(KeyModifiers::CONTROL) || !key.modifiers.contains(KeyModifiers::SHIFT) {
                                app.quit();
                            }
                        }

                        // Number keys for tabs 1-9
                        KeyCode::Char('1') => app.select_tab(0),
                        KeyCode::Char('2') => app.select_tab(1),
                        KeyCode::Char('3') => app.select_tab(2),
                        KeyCode::Char('4') => app.select_tab(3),
                        KeyCode::Char('5') => app.select_tab(4),
                        KeyCode::Char('6') => app.select_tab(5),
                        KeyCode::Char('7') => app.select_tab(6),
                        KeyCode::Char('8') => app.select_tab(7),
                        KeyCode::Char('9') => app.select_tab(8),
                        KeyCode::Char('0') => app.select_tab(9),  // Room Vision
                        KeyCode::Char('-') => app.select_tab(10), // Pilot Analysis
                        KeyCode::Char('=') => app.select_tab(11), // Vital Signs

                        // Function keys for all 12 tabs
                        KeyCode::F(1) => app.select_tab(0),   // Dashboard
                        KeyCode::F(2) => app.select_tab(1),   // Constellation
                        KeyCode::F(3) => app.select_tab(2),   // 3D Waterfall
                        KeyCode::F(4) => app.select_tab(3),   // Phase Analysis
                        KeyCode::F(5) => app.select_tab(4),   // Subcarrier Control
                        KeyCode::F(6) => app.select_tab(5),   // ML Detection
                        KeyCode::F(7) => app.select_tab(6),   // Activity Recognition
                        KeyCode::F(8) => app.select_tab(7),   // Signal Processing
                        KeyCode::F(9) => app.select_tab(8),   // Network Analysis
                        KeyCode::F(10) => app.select_tab(9),  // Room Vision
                        KeyCode::F(11) => app.select_tab(10), // Pilot Analysis
                        KeyCode::F(12) => app.select_tab(11), // Vital Signs

                        // Tab navigation
                        KeyCode::Tab => app.next_tab(),
                        KeyCode::BackTab => app.previous_tab(),

                        // Control shortcuts
                        KeyCode::Char(' ') => app.toggle_pause(),
                        KeyCode::Char('r') | KeyCode::Char('R') => {
                            if key.modifiers.contains(KeyModifiers::CONTROL) {
                                // Ctrl+R - Export to RRD format
                                info!("RRD export triggered");
                                let buffer = app.csi_buffer.lock().unwrap();
                                let frames: Vec<CSIFrame> = buffer.iter().cloned().collect();
                                drop(buffer);

                                if !frames.is_empty() {
                                    let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
                                    let rrd_path = format!("./csi_exports/csi_commands_{}.sh", timestamp);

                                    let _ = std::fs::create_dir_all("./csi_exports");

                                    match export::rrd::export(&frames, &rrd_path) {
                                        Ok(_) => {
                                            info!("Exported RRD commands to {}", rrd_path);
                                            app.export_status = Some(format!("RRD script: {}", rrd_path));
                                        },
                                        Err(e) => {
                                            info!("RRD export failed: {}", e);
                                            app.export_status = Some(format!("RRD export failed: {}", e));
                                        }
                                    }
                                } else {
                                    app.export_status = Some("No data to export".to_string());
                                }
                            } else {
                                // Regular 'r' key - reset view
                                info!("Reset view");
                                // TODO: Implement per-tab view reset
                            }
                        }
                        KeyCode::Char('e') | KeyCode::Char('E') => {
                            if key.modifiers.contains(KeyModifiers::CONTROL) {
                                // Ctrl+E - Export to CSV
                                info!("CSV export triggered");
                                let buffer = app.csi_buffer.lock().unwrap();
                                let frames: Vec<CSIFrame> = buffer.iter().cloned().collect();
                                drop(buffer); // Release lock

                                if !frames.is_empty() {
                                    let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
                                    let csv_path = format!("./csi_exports/csi_data_{}.csv", timestamp);

                                    // Create export directory if it doesn't exist
                                    let _ = std::fs::create_dir_all("./csi_exports");

                                    match export::export_frames(&frames, &csv_path, export::ExportFormat::CSV) {
                                        Ok(_) => {
                                            info!("Exported {} frames to {}", frames.len(), csv_path);
                                            app.export_status = Some(format!("Exported to {}", csv_path));
                                        },
                                        Err(e) => {
                                            info!("Export failed: {}", e);
                                            app.export_status = Some(format!("Export failed: {}", e));
                                        }
                                    }
                                } else {
                                    app.export_status = Some("No data to export".to_string());
                                }
                            }
                        }
                        KeyCode::Char('s') | KeyCode::Char('S') => {
                            if key.modifiers.contains(KeyModifiers::CONTROL) {
                                // Ctrl+S - Toggle rerun.io streaming
                                #[cfg(feature = "streaming")]
                                {
                                    info!("Toggling rerun streaming");
                                    let enabled = app.toggle_streaming();
                                    app.streaming_status = Some(if enabled {
                                        "Rerun streaming started - Launch rerun viewer to see live data".to_string()
                                    } else {
                                        "Rerun streaming stopped".to_string()
                                    });
                                }
                                #[cfg(not(feature = "streaming"))]
                                {
                                    app.export_status = Some("Streaming not enabled. Compile with --features streaming".to_string());
                                }
                            }
                        }
                        KeyCode::Char('?') | KeyCode::Char('/') => {
                            info!("Show help");
                            // TODO: Implement help dialog
                        }

                        // Zoom controls
                        KeyCode::Char('+') | KeyCode::Char('=') => {
                            if !key.modifiers.contains(KeyModifiers::SHIFT) {
                                info!("Zoom in");
                                // TODO: Implement per-tab zoom
                            }
                        }
                        KeyCode::Char('-') | KeyCode::Char('_') => {
                            if !key.modifiers.contains(KeyModifiers::SHIFT) {
                                info!("Zoom out");
                                // TODO: Implement per-tab zoom
                            }
                        }

                        // Arrow keys for panning
                        KeyCode::Up => {
                            info!("Pan up");
                            // TODO: Implement per-tab panning
                        }
                        KeyCode::Down => {
                            info!("Pan down");
                            // TODO: Implement per-tab panning
                        }
                        KeyCode::Left => {
                            info!("Pan left");
                            // TODO: Implement per-tab panning
                        }
                        KeyCode::Right => {
                            info!("Pan right");
                            // TODO: Implement per-tab panning
                        }

                        // Signal Processing filter controls (when F7 tab is active)
                        KeyCode::Char('k') | KeyCode::Char('K') if app.current_tab == crate::types::Tab::SignalProcessing => {
                            app.signal_config.kalman_enabled = !app.signal_config.kalman_enabled;
                            info!("Kalman filter toggled: {}", app.signal_config.kalman_enabled);
                        }
                        KeyCode::Char('a') | KeyCode::Char('A') if app.current_tab == crate::types::Tab::SignalProcessing => {
                            app.signal_config.agc_compensation = !app.signal_config.agc_compensation;
                            info!("AGC compensation toggled: {}", app.signal_config.agc_compensation);
                        }
                        KeyCode::Char('w') | KeyCode::Char('W') if app.current_tab == crate::types::Tab::SignalProcessing => {
                            app.signal_config.wiener_filter_enabled = !app.signal_config.wiener_filter_enabled;
                            info!("Wiener filter toggled: {}", app.signal_config.wiener_filter_enabled);
                        }
                        KeyCode::Char('[') if app.current_tab == crate::types::Tab::SignalProcessing => {
                            app.signal_config.butterworth_cutoff = (app.signal_config.butterworth_cutoff - 1.0).max(1.0);
                            info!("Butterworth cutoff decreased: {} Hz", app.signal_config.butterworth_cutoff);
                        }
                        KeyCode::Char(']') if app.current_tab == crate::types::Tab::SignalProcessing => {
                            app.signal_config.butterworth_cutoff = (app.signal_config.butterworth_cutoff + 1.0).min(50.0);
                            info!("Butterworth cutoff increased: {} Hz", app.signal_config.butterworth_cutoff);
                        }
                        KeyCode::Char('n') | KeyCode::Char('N') if app.current_tab == crate::types::Tab::SignalProcessing => {
                            app.signal_config.noise_floor_dbm = (app.signal_config.noise_floor_dbm + 1.0).min(-50.0);
                            info!("Noise floor increased: {} dBm", app.signal_config.noise_floor_dbm);
                        }
                        KeyCode::Char('m') | KeyCode::Char('M') if app.current_tab == crate::types::Tab::SignalProcessing => {
                            app.signal_config.noise_floor_dbm = (app.signal_config.noise_floor_dbm - 1.0).max(-120.0);
                            info!("Noise floor decreased: {} dBm", app.signal_config.noise_floor_dbm);
                        }

                        KeyCode::Esc => app.quit(),
                        _ => {}
                    }
                }

                // Mouse support
                Event::Mouse(mouse) => {
                    match mouse.kind {
                        MouseEventKind::Down(MouseButton::Left) => {
                            // Check if click is on tab bar (top area)
                            if mouse.row < 4 {
                                // Rough calculation for tab selection
                                let tab_width = terminal.size()?.width / 12;
                                let tab_index = (mouse.column / tab_width) as usize;
                                if tab_index < 12 {
                                    app.select_tab(tab_index);
                                    info!("Tab {} selected via mouse", tab_index + 1);
                                }
                            }
                            // TODO: Handle clicks in content area per tab
                        }
                        MouseEventKind::ScrollUp => {
                            info!("Scroll up");
                            // TODO: Implement per-tab scroll
                        }
                        MouseEventKind::ScrollDown => {
                            info!("Scroll down");
                            // TODO: Implement per-tab scroll
                        }
                        MouseEventKind::Drag(MouseButton::Left) => {
                            // TODO: Implement drag for panning
                        }
                        _ => {}
                    }
                }

                _ => {}
            }
        }

        // Process incoming CSI frames
        let mut frames_received = false;
        while let Ok(frame) = rx.try_recv() {
            app.add_frame(frame);
            frames_received = true;
        }

        // Trigger redraw if new frames arrived (but throttled by frame rate)
        if frames_received && !app.paused {
            needs_redraw = true;
        }

        if app.should_quit {
            return Ok(());
        }
    }
}