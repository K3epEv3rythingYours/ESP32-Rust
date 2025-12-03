use crate::types::CSIFrame;
use csv::Writer;
use std::path::Path;

/// Export CSI frames to CSV format
pub fn export<P: AsRef<Path>>(
    frames: &[CSIFrame],
    path: P,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut wtr = Writer::from_path(path)?;

    // Write header
    wtr.write_record(&[
        "timestamp",
        "mac_address",
        "rssi",
        "channel",
        "bandwidth",
        "subcarrier_index",
        "amplitude",
        "phase",
    ])?;

    // Write data rows
    for frame in frames {
        let mac_str = format!(
            "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
            frame.mac_address[0],
            frame.mac_address[1],
            frame.mac_address[2],
            frame.mac_address[3],
            frame.mac_address[4],
            frame.mac_address[5],
        );

        let bandwidth_str = match frame.bandwidth {
            crate::types::Bandwidth::BW20MHz => "20MHz",
            crate::types::Bandwidth::BW40MHz => "40MHz",
            crate::types::Bandwidth::BW80MHz => "80MHz",
        };

        for (idx, sc) in frame.subcarriers.iter().enumerate() {
            wtr.write_record(&[
                frame.timestamp.to_rfc3339(),
                mac_str.clone(),
                frame.rssi.to_string(),
                frame.channel.to_string(),
                bandwidth_str.to_string(),
                idx.to_string(),
                sc.amplitude.to_string(),
                sc.phase.to_string(),
            ])?;
        }
    }

    wtr.flush()?;
    Ok(())
}

/// Export summary statistics to CSV
pub fn export_summary<P: AsRef<Path>>(
    frames: &[CSIFrame],
    path: P,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut wtr = Writer::from_path(path)?;

    // Write header
    wtr.write_record(&[
        "timestamp",
        "rssi",
        "channel",
        "avg_amplitude",
        "max_amplitude",
        "min_amplitude",
        "std_amplitude",
        "avg_phase",
    ])?;

    // Write summary for each frame
    for frame in frames {
        let amplitudes: Vec<f32> = frame.subcarriers.iter()
            .map(|sc| sc.amplitude)
            .collect();

        let phases: Vec<f32> = frame.subcarriers.iter()
            .map(|sc| sc.phase)
            .collect();

        let avg_amp = amplitudes.iter().sum::<f32>() / amplitudes.len() as f32;
        let max_amp = amplitudes.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
        let min_amp = amplitudes.iter().fold(f32::INFINITY, |a, &b| a.min(b));

        let variance = amplitudes.iter()
            .map(|&x| (x - avg_amp).powi(2))
            .sum::<f32>() / amplitudes.len() as f32;
        let std_amp = variance.sqrt();

        let avg_phase = phases.iter().sum::<f32>() / phases.len() as f32;

        wtr.write_record(&[
            frame.timestamp.to_rfc3339(),
            frame.rssi.to_string(),
            frame.channel.to_string(),
            avg_amp.to_string(),
            max_amp.to_string(),
            min_amp.to_string(),
            std_amp.to_string(),
            avg_phase.to_string(),
        ])?;
    }

    wtr.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{SubcarrierData, Bandwidth};
    use chrono::Utc;

    #[test]
    fn test_csv_export() {
        let frames = vec![
            CSIFrame {
                timestamp: Utc::now(),
                mac_address: [0x00, 0x11, 0x22, 0x33, 0x44, 0x55],
                rssi: -50,
                channel: 6,
                bandwidth: Bandwidth::BW20MHz,
                subcarriers: vec![
                    SubcarrierData { amplitude: 10.5, phase: 0.5 },
                    SubcarrierData { amplitude: 12.3, phase: 1.2 },
                ],
            }
        ];

        let result = export(&frames, "test_output.csv");
        assert!(result.is_ok());

        // Clean up
        let _ = std::fs::remove_file("test_output.csv");
    }
}
