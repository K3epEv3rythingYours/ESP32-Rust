use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect, Alignment},
    style::{Color, Modifier, Style},
    symbols,
    text::{Line, Span},
    widgets::{Axis, Block, Borders, Chart, Dataset, GraphType, List, ListItem, Paragraph, Gauge},
    Frame,
};
use ringbuffer::RingBuffer;

use crate::app::App;

/// Tab 8: Network Analysis - Real CSI-based network metrics
pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let top_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[0]);

    // Top-left: Channel quality metrics from CSI
    draw_channel_quality(f, app, top_chunks[0]);

    // Top-right: Real-time network statistics
    draw_network_stats(f, app, top_chunks[1]);

    // Bottom: SNR per subcarrier graph
    draw_snr_per_subcarrier(f, app, chunks[1]);
}

fn draw_channel_quality(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();
    let device_status = app.device_status.lock().unwrap();

    // Calculate real channel metrics from CSI data
    let mut avg_amplitude = 0.0;
    let mut max_amplitude: f32 = 0.0;
    let mut min_amplitude = f32::MAX;
    let mut total_variance = 0.0;

    if buffer.len() >= 10 {
        // Analyze last 10 frames
        let frames: Vec<_> = buffer.iter().rev().take(10).collect();
        let mut sample_count = 0;

        for frame in &frames {
            for sc in &frame.subcarriers {
                avg_amplitude += sc.amplitude;
                max_amplitude = max_amplitude.max(sc.amplitude);
                min_amplitude = min_amplitude.min(sc.amplitude);
                sample_count += 1;
            }
        }

        if sample_count > 0 {
            avg_amplitude /= sample_count as f32;

            // Calculate variance for channel stability
            for frame in &frames {
                for sc in &frame.subcarriers {
                    let diff = sc.amplitude - avg_amplitude;
                    total_variance += diff * diff;
                }
            }
            total_variance /= sample_count as f32;
        }
    }

    // Calculate SNR estimate (simplified)
    let noise_floor = app.signal_config.noise_floor_dbm as f64;
    let signal_dbm = if avg_amplitude > 0.0 {
        20.0 * (avg_amplitude as f64).log10()
    } else {
        -100.0
    };
    let snr = signal_dbm - noise_floor;

    // Determine channel quality based on variance
    let channel_quality = if total_variance < 5.0 {
        ("Excellent", Color::Green)
    } else if total_variance < 15.0 {
        ("Good", Color::Yellow)
    } else if total_variance < 30.0 {
        ("Fair", Color::Yellow)
    } else {
        ("Poor", Color::Red)
    };

    let quality_text = vec![
        Line::from(vec![Span::styled(
            "Channel Quality Analysis",
            Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Quality:        "),
            Span::styled(channel_quality.0, Style::default().fg(channel_quality.1).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::raw("SNR:            "),
            Span::styled(
                format!("{:.1} dB", snr),
                Style::default().fg(if snr > 20.0 { Color::Green } else if snr > 10.0 { Color::Yellow } else { Color::Red }),
            ),
        ]),
        Line::from(vec![
            Span::raw("Signal:         "),
            Span::styled(
                format!("{:.1} dBm", signal_dbm),
                Style::default().fg(Color::Cyan),
            ),
        ]),
        Line::from(vec![
            Span::raw("Avg Amplitude:  "),
            Span::styled(format!("{:.1}", avg_amplitude), Style::default().fg(Color::Blue)),
        ]),
        Line::from(vec![
            Span::raw("Variance:       "),
            Span::styled(
                format!("{:.1}", total_variance),
                Style::default().fg(if total_variance < 10.0 { Color::Green } else { Color::Yellow }),
            ),
        ]),
        Line::from(vec![
            Span::raw("Status:         "),
            Span::styled(
                if device_status.connected { "Connected" } else { "Disconnected" },
                Style::default().fg(if device_status.connected { Color::Green } else { Color::Red }),
            ),
        ]),
    ];

    let quality_widget = Paragraph::new(quality_text)
        .block(
            Block::default()
                .title("Real-time Channel Quality")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .alignment(Alignment::Left);

    f.render_widget(quality_widget, area);
}

fn draw_network_stats(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();
    let device_status = app.device_status.lock().unwrap();

    // Calculate packet statistics
    let total_frames = buffer.len();
    let fps = device_status.frames_per_second;

    // Estimate channel utilization from CSI variance
    let mut channel_utilization = 0.0;
    if buffer.len() >= 5 {
        let recent_frames: Vec<_> = buffer.iter().rev().take(5).collect();
        for frame in &recent_frames {
            let active_subcarriers = frame.subcarriers.iter()
                .filter(|sc| sc.amplitude > 10.0) // Threshold for active subcarrier
                .count();
            channel_utilization += active_subcarriers as f32 / 64.0;
        }
        channel_utilization = (channel_utilization / 5.0 * 100.0).min(100.0);
    }

    let stats_text = vec![
        Line::from(vec![Span::styled(
            "Network Statistics",
            Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Total Frames:   "),
            Span::styled(format!("{}", total_frames), Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::raw("Frame Rate:     "),
            Span::styled(format!("{:.1} fps", fps), Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::raw("Channel Use:    "),
            Span::styled(
                format!("{:.1}%", channel_utilization),
                Style::default().fg(if channel_utilization < 50.0 { Color::Green } else if channel_utilization < 80.0 { Color::Yellow } else { Color::Red }),
            ),
        ]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Device Info:",
            Style::default().fg(Color::Gray),
        )]),
        Line::from(vec![
            Span::raw("Port: "),
            Span::styled(&device_status.port, Style::default().fg(Color::Blue)),
        ]),
        Line::from(vec![
            Span::raw("Model: "),
            Span::styled(
                &device_status.model,
                Style::default().fg(Color::Magenta),
            ),
        ]),
    ];

    let stats_widget = Paragraph::new(stats_text)
        .block(
            Block::default()
                .title("Network Metrics")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Green)),
        )
        .alignment(Alignment::Left);

    f.render_widget(stats_widget, area);
}

fn draw_snr_per_subcarrier(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();

    // Calculate SNR for each subcarrier from real CSI data
    let snr_data: Vec<(f64, f64)> = if buffer.len() >= 5 {
        // Average over last 5 frames for stability
        let recent_frames: Vec<_> = buffer.iter().rev().take(5).collect();

        (0..64).map(|i| {
            let mut avg_amplitude = 0.0;
            let mut variance = 0.0;
            let mut count = 0;

            // Calculate average amplitude for this subcarrier
            for frame in &recent_frames {
                if let Some(sc) = frame.subcarriers.get(i) {
                    avg_amplitude += sc.amplitude;
                    count += 1;
                }
            }

            if count > 0 {
                avg_amplitude /= count as f32;

                // Calculate variance (noise estimate)
                for frame in &recent_frames {
                    if let Some(sc) = frame.subcarriers.get(i) {
                        let diff = sc.amplitude - avg_amplitude;
                        variance += diff * diff;
                    }
                }
                variance /= count as f32;

                // Calculate SNR (signal / noise)
                // Using amplitude as signal strength and variance as noise
                let signal_power = avg_amplitude * avg_amplitude;
                let noise_power = variance.max(0.001); // Prevent division by zero
                let snr_linear = signal_power / noise_power;
                let snr_db = 10.0 * (snr_linear as f64).log10();

                (i as f64, snr_db.max(0.0).min(50.0)) // Clamp to reasonable range
            } else {
                (i as f64, 0.0)
            }
        }).collect()
    } else {
        // No data yet
        (0..64).map(|i| (i as f64, 0.0)).collect()
    };

    // Calculate average SNR for display
    let avg_snr = snr_data.iter().map(|(_, snr)| snr).sum::<f64>() / 64.0;

    // Create threshold data
    let good_threshold_data = vec![(0.0, 20.0), (64.0, 20.0)];
    let min_threshold_data = vec![(0.0, 10.0), (64.0, 10.0)];

    // Create multiple datasets for visual effect
    let datasets = vec![
        Dataset::default()
            .name(format!("SNR per Subcarrier (Avg: {:.1} dB)", avg_snr))
            .marker(symbols::Marker::Braille)
            .style(Style::default().fg(Color::Cyan))
            .graph_type(GraphType::Line)
            .data(&snr_data),
        // Add threshold line at 20 dB (good SNR)
        Dataset::default()
            .name("Good SNR Threshold")
            .marker(symbols::Marker::HalfBlock)
            .style(Style::default().fg(Color::Green))
            .graph_type(GraphType::Line)
            .data(&good_threshold_data),
        // Add threshold line at 10 dB (minimum SNR)
        Dataset::default()
            .name("Min SNR Threshold")
            .marker(symbols::Marker::HalfBlock)
            .style(Style::default().fg(Color::Yellow))
            .graph_type(GraphType::Line)
            .data(&min_threshold_data),
    ];

    let chart = Chart::new(datasets)
        .block(
            Block::default()
                .title("Real-time SNR Analysis (per Subcarrier)")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow)),
        )
        .x_axis(
            Axis::default()
                .title("Subcarrier Index")
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, 64.0])
                .labels(vec![
                    Span::from("0"),
                    Span::from("16"),
                    Span::from("32"),
                    Span::from("48"),
                    Span::from("64"),
                ]),
        )
        .y_axis(
            Axis::default()
                .title("SNR (dB)")
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, 50.0])
                .labels(vec![
                    Span::from("0"),
                    Span::from("10"),
                    Span::from("20"),
                    Span::from("30"),
                    Span::from("40"),
                    Span::from("50"),
                ]),
        );

    f.render_widget(chart, area);
}