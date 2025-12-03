use anyhow::{Context, Result};
use chrono::Utc;
use log::{debug, warn};
use num_complex::Complex32;
use serialport::{SerialPort, SerialPortInfo};
use std::time::Duration;
use tokio::sync::mpsc;

use crate::types::{Bandwidth, CSIFrame, SubcarrierData};

pub mod parser;

/// Buffer for parsing CSI data from multiple lines
#[derive(Default)]
struct CSIParseBuffer {
    mac: [u8; 6],
    rssi: i8,
    channel: u8,
}

/// Serial port manager for ESP32 communication
pub struct SerialManager {
    port: Option<Box<dyn SerialPort>>,
    tx: mpsc::Sender<CSIFrame>,
}

impl SerialManager {
    pub fn new(tx: mpsc::Sender<CSIFrame>) -> Self {
        Self { port: None, tx }
    }

    /// List available serial ports
    pub fn list_ports() -> Result<Vec<SerialPortInfo>> {
        serialport::available_ports().context("Failed to list serial ports")
    }

    /// Connect to a serial port
    pub fn connect(&mut self, port_name: &str, baud_rate: u32) -> Result<()> {
        let port = serialport::new(port_name, baud_rate)
            .timeout(Duration::from_millis(100))
            .open()
            .context("Failed to open serial port")?;

        self.port = Some(port);
        Ok(())
    }

    /// Read and parse CSI frames
    pub async fn read_frames(&mut self) -> Result<()> {
        if let Some(port) = &mut self.port {
            let mut buffer = vec![0u8; 4096];
            static mut LINE_BUFFER: Vec<u8> = Vec::new();

            match port.read(&mut buffer) {
                Ok(n) if n > 0 => {
                    // Append to line buffer
                    unsafe {
                        LINE_BUFFER.extend_from_slice(&buffer[..n]);

                        // Process complete lines
                        while let Some(newline_pos) = LINE_BUFFER.iter().position(|&b| b == b'\n') {
                            let line = String::from_utf8_lossy(&LINE_BUFFER[..newline_pos]);

                            // Parse CSI data lines
                            if let Some(frame) = self.parse_csi_line(&line) {
                                let _ = self.tx.send(frame).await;
                            }

                            // Remove processed line
                            LINE_BUFFER.drain(..=newline_pos);
                        }

                        // Prevent buffer overflow
                        if LINE_BUFFER.len() > 8192 {
                            LINE_BUFFER.clear();
                        }
                    }
                }
                Ok(_) => {}
                Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => {}
                Err(e) => {
                    warn!("Serial read error: {}", e);
                    return Err(e.into());
                }
            }
        }
        Ok(())
    }

    /// Parse CSI line from ESP32 text output
    fn parse_csi_line(&self, line: &str) -> Option<CSIFrame> {
        // Parse the actual CSISniffer output format from esp-csi-rs
        // Format:
        // mac: XX:XX:XX:XX:XX:XX
        // rssi: -XX
        // channel: X
        // csi raw data: [values...]

        static mut CSI_BUFFER: Option<CSIParseBuffer> = None;

        // Initialize buffer if needed
        unsafe {
            if CSI_BUFFER.is_none() {
                CSI_BUFFER = Some(CSIParseBuffer::default());
            }
            let buffer = CSI_BUFFER.as_mut().unwrap();

            // Parse MAC address line
            if line.starts_with("mac: ") {
                let mac_str = &line[5..];
                let parts: Vec<&str> = mac_str.split(':').collect();
                if parts.len() == 6 {
                    for (i, part) in parts.iter().enumerate() {
                        if let Ok(byte) = u8::from_str_radix(part.trim(), 16) {
                            buffer.mac[i] = byte;
                        }
                    }
                }
                return None;
            }

            // Parse RSSI line
            if line.starts_with("rssi: ") {
                if let Ok(rssi) = line[6..].trim().parse::<i8>() {
                    buffer.rssi = rssi;
                }
                return None;
            }

            // Parse channel line
            if line.starts_with("channel: ") {
                if let Ok(channel) = line[9..].trim().parse::<u8>() {
                    buffer.channel = channel;
                }
                return None;
            }

            // Parse CSI raw data line and create frame
            if line.starts_with("csi raw data:") || line.starts_with("[") {
                let data_str = if line.starts_with("csi raw data:") {
                    line[13..].trim() // Fixed: "csi raw data:" is 13 chars, not 14
                } else {
                    line
                };

                // Parse the array of values
                if let Some(start) = data_str.find('[') {
                    if let Some(end) = data_str.find(']') {
                        let values_str = &data_str[start + 1..end];
                        let values: Vec<i16> = values_str
                            .split(',')
                            .filter_map(|s| s.trim().parse().ok())
                            .collect();

                        // Convert raw CSI data to subcarriers (I/Q pairs)
                        let mut subcarriers = Vec::with_capacity(64);

                        // Process CSI data as I/Q pairs
                        for i in 0..64.min(values.len() / 2) {
                            let idx = i * 2;
                            let i_val = values[idx] as f32;
                            let q_val = if idx + 1 < values.len() {
                                values[idx + 1] as f32
                            } else {
                                0.0
                            };

                            let amplitude = (i_val * i_val + q_val * q_val).sqrt();
                            let phase = q_val.atan2(i_val);

                            subcarriers.push(SubcarrierData {
                                index: i as u16,
                                amplitude,
                                phase,
                                complex: Complex32::from_polar(amplitude, phase),
                            });
                        }

                        // Return complete CSI frame
                        return Some(CSIFrame {
                            timestamp: Utc::now(),
                            mac_address: buffer.mac,
                            rssi: buffer.rssi,
                            channel: buffer.channel,
                            bandwidth: Bandwidth::BW20MHz,
                            subcarriers,
                        });
                    }
                }
            }
        }

        None
    }

    /// Parse CSI frame from binary data
    fn parse_csi_frame(&self, data: &[u8]) -> Result<CSIFrame> {
        // Simplified parsing - extend based on actual ESP32 format
        if data.len() < 20 {
            anyhow::bail!("Frame too short");
        }

        let mut mac = [0u8; 6];
        mac.copy_from_slice(&data[8..14]);

        let rssi = data[14] as i8;
        let channel = data[15];
        let bandwidth = match data[16] {
            20 => Bandwidth::BW20MHz,
            40 => Bandwidth::BW40MHz,
            80 => Bandwidth::BW80MHz,
            _ => Bandwidth::BW20MHz,
        };

        // Parse subcarrier data (simplified)
        let subcarrier_count = bandwidth.subcarrier_count();
        let mut subcarriers = Vec::with_capacity(subcarrier_count);

        for i in 0..subcarrier_count.min((data.len() - 20) / 8) {
            let offset = 20 + i * 8;
            if offset + 8 <= data.len() {
                let amp = f32::from_le_bytes([
                    data[offset],
                    data[offset + 1],
                    data[offset + 2],
                    data[offset + 3],
                ]);
                let phase = f32::from_le_bytes([
                    data[offset + 4],
                    data[offset + 5],
                    data[offset + 6],
                    data[offset + 7],
                ]);

                subcarriers.push(SubcarrierData {
                    index: i as u16,
                    amplitude: amp,
                    phase,
                    complex: Complex32::from_polar(amp, phase),
                });
            }
        }

        Ok(CSIFrame {
            timestamp: Utc::now(),
            mac_address: mac,
            rssi,
            channel,
            bandwidth,
            subcarriers,
        })
    }

    pub fn disconnect(&mut self) {
        self.port = None;
    }

    pub fn is_connected(&self) -> bool {
        self.port.is_some()
    }
}
