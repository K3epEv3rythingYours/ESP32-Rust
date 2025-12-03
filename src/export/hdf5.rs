use crate::types::CSIFrame;
use std::path::Path;

#[cfg(feature = "hdf5_export")]
use hdf5::File;

/// Export CSI frames to HDF5 format
#[cfg(feature = "hdf5_export")]
pub fn export<P: AsRef<Path>>(
    frames: &[CSIFrame],
    path: P,
) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::create(path.as_ref())?;

    // Create groups
    let root = file.group("csi_data")?;
    let metadata_group = root.create_group("metadata")?;
    let data_group = root.create_group("data")?;

    // Write metadata
    metadata_group.new_attr::<hdf5::types::VarLenUnicode>()
        .create("version")?
        .write_scalar(&"1.0".into())?;

    metadata_group.new_attr::<u64>()
        .create("num_frames")?
        .write_scalar(&(frames.len() as u64))?;

    // Prepare data arrays
    let mut timestamps: Vec<i64> = Vec::new();
    let mut rssis: Vec<i8> = Vec::new();
    let mut channels: Vec<u8> = Vec::new();
    let mut amplitudes: Vec<Vec<f32>> = Vec::new();
    let mut phases: Vec<Vec<f32>> = Vec::new();

    for frame in frames {
        timestamps.push(frame.timestamp.timestamp_millis());
        rssis.push(frame.rssi);
        channels.push(frame.channel);

        let amp: Vec<f32> = frame.subcarriers.iter()
            .map(|sc| sc.amplitude)
            .collect();
        let ph: Vec<f32> = frame.subcarriers.iter()
            .map(|sc| sc.phase)
            .collect();

        amplitudes.push(amp);
        phases.push(ph);
    }

    // Write datasets
    let timestamp_ds = data_group.new_dataset::<i64>()
        .shape([timestamps.len()])
        .create("timestamps")?;
    timestamp_ds.write(&timestamps)?;

    let rssi_ds = data_group.new_dataset::<i8>()
        .shape([rssis.len()])
        .create("rssi")?;
    rssi_ds.write(&rssis)?;

    let channel_ds = data_group.new_dataset::<u8>()
        .shape([channels.len()])
        .create("channels")?;
    channel_ds.write(&channels)?;

    // Write 2D amplitude data
    let num_subcarriers = if !amplitudes.is_empty() {
        amplitudes[0].len()
    } else {
        0
    };

    if num_subcarriers > 0 {
        let mut flat_amplitudes: Vec<f32> = Vec::new();
        let mut flat_phases: Vec<f32> = Vec::new();

        for amp_vec in &amplitudes {
            flat_amplitudes.extend(amp_vec);
        }
        for ph_vec in &phases {
            flat_phases.extend(ph_vec);
        }

        let amp_ds = data_group.new_dataset::<f32>()
            .shape([frames.len(), num_subcarriers])
            .create("amplitudes")?;
        amp_ds.write(&flat_amplitudes)?;

        let phase_ds = data_group.new_dataset::<f32>()
            .shape([frames.len(), num_subcarriers])
            .create("phases")?;
        phase_ds.write(&flat_phases)?;
    }

    Ok(())
}

/// Fallback export when HDF5 feature is disabled
#[cfg(not(feature = "hdf5_export"))]
pub fn export<P: AsRef<Path>>(
    _frames: &[CSIFrame],
    _path: P,
) -> Result<(), Box<dyn std::error::Error>> {
    Err("HDF5 export not available. Enable the 'hdf5_export' feature.".into())
}

#[cfg(test)]
#[cfg(feature = "hdf5_export")]
mod tests {
    use super::*;
    use crate::types::{SubcarrierData, Bandwidth};
    use chrono::Utc;

    #[test]
    fn test_hdf5_export() {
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

        let result = export(&frames, "test_output.h5");
        assert!(result.is_ok());

        // Clean up
        let _ = std::fs::remove_file("test_output.h5");
    }
}
