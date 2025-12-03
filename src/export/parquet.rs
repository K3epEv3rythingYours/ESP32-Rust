use crate::types::CSIFrame;
use arrow::array::{
    ArrayRef, Float32Array, Int8Array, StringArray, TimestampMillisecondArray, UInt8Array,
};
use arrow::datatypes::{DataType, Field, Schema, TimeUnit};
use arrow::record_batch::RecordBatch;
use parquet::arrow::ArrowWriter;
use parquet::file::properties::WriterProperties;
use std::fs::File;
use std::path::Path;
use std::sync::Arc;

/// Export CSI frames to Apache Parquet format
pub fn export<P: AsRef<Path>>(
    frames: &[CSIFrame],
    path: P,
) -> Result<(), Box<dyn std::error::Error>> {
    // Define schema
    let schema = Arc::new(Schema::new(vec![
        Field::new(
            "timestamp",
            DataType::Timestamp(TimeUnit::Millisecond, None),
            false,
        ),
        Field::new("mac_address", DataType::Utf8, false),
        Field::new("rssi", DataType::Int8, false),
        Field::new("channel", DataType::UInt8, false),
        Field::new("bandwidth", DataType::Utf8, false),
        Field::new("subcarrier_index", DataType::UInt8, false),
        Field::new("amplitude", DataType::Float32, false),
        Field::new("phase", DataType::Float32, false),
    ]));

    // Flatten frames into columnar format
    let mut timestamps = Vec::new();
    let mut mac_addresses = Vec::new();
    let mut rssis = Vec::new();
    let mut channels = Vec::new();
    let mut bandwidths = Vec::new();
    let mut subcarrier_indices = Vec::new();
    let mut amplitudes = Vec::new();
    let mut phases = Vec::new();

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
            timestamps.push(frame.timestamp.timestamp_millis());
            mac_addresses.push(mac_str.clone());
            rssis.push(frame.rssi);
            channels.push(frame.channel);
            bandwidths.push(bandwidth_str);
            subcarrier_indices.push(idx as u8);
            amplitudes.push(sc.amplitude);
            phases.push(sc.phase);
        }
    }

    // Create Arrow arrays
    let timestamp_array = Arc::new(TimestampMillisecondArray::from(timestamps)) as ArrayRef;
    let mac_array = Arc::new(StringArray::from(mac_addresses)) as ArrayRef;
    let rssi_array = Arc::new(Int8Array::from(rssis)) as ArrayRef;
    let channel_array = Arc::new(UInt8Array::from(channels)) as ArrayRef;
    let bandwidth_array = Arc::new(StringArray::from(bandwidths)) as ArrayRef;
    let subcarrier_array = Arc::new(UInt8Array::from(subcarrier_indices)) as ArrayRef;
    let amplitude_array = Arc::new(Float32Array::from(amplitudes)) as ArrayRef;
    let phase_array = Arc::new(Float32Array::from(phases)) as ArrayRef;

    // Create record batch
    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![
            timestamp_array,
            mac_array,
            rssi_array,
            channel_array,
            bandwidth_array,
            subcarrier_array,
            amplitude_array,
            phase_array,
        ],
    )?;

    // Write to Parquet file
    let file = File::create(path)?;
    let props = WriterProperties::builder()
        .set_compression(parquet::basic::Compression::SNAPPY)
        .build();

    let mut writer = ArrowWriter::try_new(file, schema, Some(props))?;
    writer.write(&batch)?;
    writer.close()?;

    Ok(())
}

/// Export aggregated CSI data (faster, smaller files)
pub fn export_aggregated<P: AsRef<Path>>(
    frames: &[CSIFrame],
    path: P,
) -> Result<(), Box<dyn std::error::Error>> {
    // Schema for aggregated data
    let schema = Arc::new(Schema::new(vec![
        Field::new(
            "timestamp",
            DataType::Timestamp(TimeUnit::Millisecond, None),
            false,
        ),
        Field::new("rssi", DataType::Int8, false),
        Field::new("channel", DataType::UInt8, false),
        Field::new("avg_amplitude", DataType::Float32, false),
        Field::new("max_amplitude", DataType::Float32, false),
        Field::new("min_amplitude", DataType::Float32, false),
        Field::new("std_amplitude", DataType::Float32, false),
    ]));

    let mut timestamps = Vec::new();
    let mut rssis = Vec::new();
    let mut channels = Vec::new();
    let mut avg_amplitudes = Vec::new();
    let mut max_amplitudes = Vec::new();
    let mut min_amplitudes = Vec::new();
    let mut std_amplitudes = Vec::new();

    for frame in frames {
        let amplitudes: Vec<f32> = frame.subcarriers.iter()
            .map(|sc| sc.amplitude)
            .collect();

        let avg = amplitudes.iter().sum::<f32>() / amplitudes.len() as f32;
        let max = amplitudes.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
        let min = amplitudes.iter().fold(f32::INFINITY, |a, &b| a.min(b));

        let variance = amplitudes.iter()
            .map(|&x| (x - avg).powi(2))
            .sum::<f32>() / amplitudes.len() as f32;
        let std = variance.sqrt();

        timestamps.push(frame.timestamp.timestamp_millis());
        rssis.push(frame.rssi);
        channels.push(frame.channel);
        avg_amplitudes.push(avg);
        max_amplitudes.push(max);
        min_amplitudes.push(min);
        std_amplitudes.push(std);
    }

    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![
            Arc::new(TimestampMillisecondArray::from(timestamps)) as ArrayRef,
            Arc::new(Int8Array::from(rssis)) as ArrayRef,
            Arc::new(UInt8Array::from(channels)) as ArrayRef,
            Arc::new(Float32Array::from(avg_amplitudes)) as ArrayRef,
            Arc::new(Float32Array::from(max_amplitudes)) as ArrayRef,
            Arc::new(Float32Array::from(min_amplitudes)) as ArrayRef,
            Arc::new(Float32Array::from(std_amplitudes)) as ArrayRef,
        ],
    )?;

    let file = File::create(path)?;
    let props = WriterProperties::builder()
        .set_compression(parquet::basic::Compression::SNAPPY)
        .build();

    let mut writer = ArrowWriter::try_new(file, schema, Some(props))?;
    writer.write(&batch)?;
    writer.close()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{SubcarrierData, Bandwidth};
    use chrono::Utc;

    #[test]
    fn test_parquet_export() {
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

        let result = export(&frames, "test_output.parquet");
        assert!(result.is_ok());

        // Clean up
        let _ = std::fs::remove_file("test_output.parquet");
    }
}
