use chrono::Utc;
use num_complex::Complex32;
use std::f32::consts::PI;
use tokio::sync::mpsc;
use tokio::time::{interval, Duration};

use crate::types::{Bandwidth, CSIFrame, SubcarrierData};

/// Generate test CSI frames for visualization testing
pub async fn generate_test_frames(tx: mpsc::Sender<CSIFrame>) {
    let mut frame_count = 0u32;
    let mut ticker = interval(Duration::from_millis(100)); // 10 FPS

    loop {
        ticker.tick().await;

        // Create varying RSSI that oscillates
        let rssi = -50 - (20.0 * (frame_count as f32 * 0.05).sin()) as i8;

        // Cycle through channels
        let channel = 1 + (frame_count / 100) as u8 % 11;

        // Generate subcarrier data with interesting patterns
        let mut subcarriers = Vec::with_capacity(64);
        for i in 0..64 {
            // Create amplitude with frequency-dependent variation
            let base_amp = 50.0 + 30.0 * ((i as f32) * 0.1).sin();
            let time_variation = 10.0 * ((frame_count as f32) * 0.02).cos();
            let amplitude = (base_amp + time_variation).abs();

            // Create phase with doppler-like shifts
            let base_phase = (i as f32) * PI / 32.0;
            let doppler = PI * 0.1 * (frame_count as f32) * 0.01;
            let phase = base_phase + doppler;

            subcarriers.push(SubcarrierData {
                index: i as u16,
                amplitude,
                phase,
                complex: Complex32::from_polar(amplitude, phase),
            });
        }

        // Simulate activity patterns
        if frame_count % 200 < 100 {
            // Simulate walking pattern - higher frequency variations
            for sc in &mut subcarriers {
                sc.amplitude *= 1.0 + 0.2 * ((frame_count as f32) * 0.5).sin();
                sc.phase += 0.1 * ((frame_count as f32) * 0.3).cos();
            }
        }

        let frame = CSIFrame {
            timestamp: Utc::now(),
            mac_address: [0x48, 0xf6, 0xee, 0x99, 0xc9, 0x38],
            rssi,
            channel,
            bandwidth: Bandwidth::BW20MHz,
            subcarriers,
        };

        if tx.send(frame).await.is_err() {
            break;
        }

        frame_count += 1;

        if frame_count % 50 == 0 {
            log::debug!("Generated {} test frames", frame_count);
        }
    }
}