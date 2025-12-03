use crate::types::CSIFrame;
use tokio::sync::mpsc;

#[cfg(feature = "streaming")]
use rerun::{RecordingStreamBuilder, demo_util::grid};

pub struct RerunStreamer {
    frame_count: u64,
    app_name: String,
    #[cfg(feature = "streaming")]
    rec: Option<rerun::RecordingStream>,
}

impl RerunStreamer {
    pub fn new(app_name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        #[cfg(feature = "streaming")]
        {
            // Initialize rerun recording stream
            let rec = RecordingStreamBuilder::new(app_name)
                .spawn()?;

            // Set up the recording as the global default
            rerun::RecordingStream::set_global(rerun::StoreKind::Recording, Some(rec.clone()));

            Ok(Self {
                frame_count: 0,
                app_name: app_name.to_string(),
                rec: Some(rec),
            })
        }

        #[cfg(not(feature = "streaming"))]
        {
            eprintln!("Warning: Rerun streaming not enabled. Compile with --features streaming");
            Ok(Self {
                frame_count: 0,
                app_name: app_name.to_string(),
            })
        }
    }

    pub fn stream_frame(&mut self, frame: &CSIFrame) -> Result<(), Box<dyn std::error::Error>> {
        self.frame_count += 1;

        #[cfg(feature = "streaming")]
        {
            use rerun::external::ndarray;

            if let Some(rec) = &self.rec {
                // Set the time for this frame
                rec.set_time_seconds("timestamp", frame.timestamp.timestamp() as f64);
                rec.set_time_sequence("frame", self.frame_count as i64);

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
                    let heatmap = ndarray::Array2::from_shape_vec(
                        (8, 8),
                        amplitudes.clone()
                    )?;
                    rec.log("csi/heatmap", &rerun::DepthImage::try_from(heatmap)?)?;
                }

                // Calculate and log variance for motion detection
                let mean_amp = amplitudes.iter().sum::<f32>() / amplitudes.len() as f32;
                let variance = amplitudes.iter()
                    .map(|&amp| (amp - mean_amp).powi(2))
                    .sum::<f32>() / amplitudes.len() as f32;
                rec.log("csi/variance", &rerun::Scalar::new(variance as f64))?;

                // Log motion detection (threshold at 5.0)
                let motion_detected = variance > 5.0;
                rec.log("csi/motion", &rerun::Scalar::new(if motion_detected { 1.0 } else { 0.0 }))?;

                // Create a 3D point cloud visualization
                let points_3d: Vec<[f32; 3]> = frame.subcarriers.iter()
                    .enumerate()
                    .map(|(i, sc)| {
                        [
                            i as f32,                    // X: subcarrier index
                            sc.amplitude,                // Y: amplitude
                            sc.phase / std::f32::consts::PI * 180.0,  // Z: phase in degrees
                        ]
                    })
                    .collect();

                rec.log("csi/points3d", &rerun::Points3D::new(points_3d)
                    .with_colors([rerun::Color::from_rgb(0, 255, 255)])
                    .with_radii([2.0]))?;

                // Log SNR estimate
                let noise_floor = -90.0; // dBm
                let signal_dbm = if mean_amp > 0.0 {
                    20.0 * (mean_amp as f64).log10()
                } else {
                    -100.0
                };
                let snr = signal_dbm - noise_floor;
                rec.log("csi/snr", &rerun::Scalar::new(snr))?;

                // Log occupancy estimate based on variance
                let occupancy = if variance < 2.0 {
                    0 // Empty
                } else if variance < 8.0 {
                    1 // 1 person
                } else if variance < 20.0 {
                    2 // 2 people
                } else {
                    3 // 3+ people
                };
                rec.log("csi/occupancy", &rerun::Scalar::new(occupancy as f64))?;
            }
        }

        #[cfg(not(feature = "streaming"))]
        {
            // No-op when streaming is disabled
        }

        Ok(())
    }

    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }
}

/// Streaming task for continuous CSI data streaming
pub async fn streaming_task(
    mut rx: mpsc::Receiver<CSIFrame>,
    app_name: String,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut streamer = RerunStreamer::new(&app_name)?;

    while let Some(frame) = rx.recv().await {
        if let Err(e) = streamer.stream_frame(&frame) {
            eprintln!("Streaming error: {}", e);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_streamer_creation() {
        let streamer = RerunStreamer::new("test-app");
        assert!(streamer.is_ok());
    }
}
