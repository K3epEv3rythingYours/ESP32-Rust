/// Export CSI data as Rerun recording format (.rrd) for playback
use crate::types::CSIFrame;
use anyhow::Result;
use rerun::{RecordingStreamBuilder, StoreKind};
use std::path::Path;

pub fn export_rerun_recording(frames: &[CSIFrame], output_path: &Path) -> Result<()> {
    // Create a recording stream that saves to file
    let rec = RecordingStreamBuilder::new("ESP32-CSI-Recording")
        .save(output_path)?;

    // Log all frames to the recording
    for (idx, frame) in frames.iter().enumerate() {
        // Set time
        rec.set_time_seconds("timestamp", frame.timestamp.timestamp() as f64);
        rec.set_time_sequence("frame", idx as i64);

        // Extract amplitude and phase data
        let amplitudes: Vec<f32> = frame.subcarriers.iter()
            .map(|sc| sc.amplitude)
            .collect();
        let phases: Vec<f32> = frame.subcarriers.iter()
            .map(|sc| sc.phase)
            .collect();

        // Log amplitude as a line plot
        let amp_points: Vec<[f32; 2]> = amplitudes.iter()
            .enumerate()
            .map(|(i, &amp)| [i as f32, amp])
            .collect();
        rec.log("csi/amplitude", &rerun::LineStrips2D::new([amp_points]))?;

        // Log phase as a line plot
        let phase_points: Vec<[f32; 2]> = phases.iter()
            .enumerate()
            .map(|(i, &phase)| [i as f32, phase])
            .collect();
        rec.log("csi/phase", &rerun::LineStrips2D::new([phase_points]))?;

        // Log RSSI as a scalar
        rec.log("csi/rssi", &rerun::Scalar::new(frame.rssi as f64))?;

        // Log channel as a scalar
        rec.log("csi/channel", &rerun::Scalar::new(frame.channel as f64))?;

        // Create heatmap (8x8 grid from 64 subcarriers)
        if amplitudes.len() == 64 {
            use rerun::external::ndarray;
            let heatmap = ndarray::Array2::from_shape_vec(
                (8, 8),
                amplitudes.clone()
            )?;
            rec.log("csi/heatmap", &rerun::DepthImage::try_from(heatmap)?)?;
        }

        // Calculate variance for motion detection
        let mean_amp = amplitudes.iter().sum::<f32>() / amplitudes.len() as f32;
        let variance = amplitudes.iter()
            .map(|&amp| (amp - mean_amp).powi(2))
            .sum::<f32>() / amplitudes.len() as f32;
        rec.log("csi/variance", &rerun::Scalar::new(variance as f64))?;

        // Log motion detection
        let motion_detected = variance > 5.0;
        rec.log("csi/motion", &rerun::Scalar::new(if motion_detected { 1.0 } else { 0.0 }))?;

        // 3D point cloud visualization
        let points_3d: Vec<[f32; 3]> = amplitudes.iter()
            .enumerate()
            .map(|(i, &amp)| {
                let angle = (i as f32 / amplitudes.len() as f32) * 2.0 * std::f32::consts::PI;
                [
                    amp * angle.cos(),
                    amp * angle.sin(),
                    phases[i]
                ]
            })
            .collect();

        rec.log("csi/points3d", &rerun::Points3D::new(points_3d)
            .with_colors([rerun::Color::from_rgb(0, 255, 255)])
            .with_radii([2.0]))?;
    }

    Ok(())
}
