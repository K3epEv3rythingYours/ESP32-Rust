use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style, Modifier},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Chart, Dataset, GraphType, Axis},
    Frame, symbols,
};
use ringbuffer::RingBuffer;

use crate::app::App;

/// Tab 3: 3D CSI Waterfall - Real-time CSI amplitude over time and frequency
pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),      // Main 3D waterfall
            Constraint::Length(4),   // Status bar
        ])
        .split(area);

    // Draw the main 3D waterfall
    draw_3d_waterfall(f, app, chunks[0]);

    // Draw status information
    draw_waterfall_status(f, app, chunks[1]);
}

fn draw_3d_waterfall(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();

    // Prepare datasets for 3D effect (multiple time slices)
    let time_slices = 20; // Number of time slices to show
    let step = buffer.len().saturating_sub(1) / time_slices.max(1);

    // Color gradient for depth effect
    let colors = [
        Color::Red,      // Most recent (front)
        Color::Yellow,
        Color::Green,
        Color::Cyan,
        Color::Blue,     // Oldest (back)
        Color::Magenta,
    ];

    // Collect all data first before creating datasets
    let mut all_data: Vec<Vec<(f64, f64)>> = Vec::new();

    if buffer.len() > 1 {
        for slice_idx in 0..time_slices {
            let frame_idx = buffer.len().saturating_sub(1 + slice_idx * step.max(1));

            if let Some(frame) = buffer.iter().nth(frame_idx) {
                // Create dataset for this time slice
                let data: Vec<(f64, f64)> = frame.subcarriers
                    .iter()
                    .enumerate()
                    .map(|(i, sc)| {
                        // Apply perspective transformation for 3D effect
                        let depth_scale = 1.0 - (slice_idx as f64 / time_slices as f64) * 0.5;
                        let y_offset = slice_idx as f64 * 2.0; // Vertical offset for depth
                        (
                            i as f64,
                            sc.amplitude as f64 * depth_scale + y_offset
                        )
                    })
                    .collect();

                all_data.push(data);
            }
        }
    }

    // Now create datasets from collected data
    let mut datasets = vec![];
    for (slice_idx, data) in all_data.iter().enumerate() {
        let color_idx = slice_idx % colors.len();
        let dataset = Dataset::default()
            .name(format!("T-{}", slice_idx))
            .marker(if slice_idx == 0 { symbols::Marker::Braille } else { symbols::Marker::Dot })
            .style(Style::default().fg(colors[color_idx]))
            .graph_type(GraphType::Line)
            .data(data);

        datasets.push(dataset);
    }

    // Fallback empty dataset if no data
    if datasets.is_empty() {
        datasets.push(
            Dataset::default()
                .name("Waiting for data")
                .marker(symbols::Marker::Braille)
                .style(Style::default().fg(Color::Gray))
                .data(&[(0.0, 0.0)])
        );
    }

    let chart = Chart::new(datasets)
        .block(
            Block::default()
                .title("3D CSI Waterfall (Subcarrier × Time × Amplitude)")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Magenta)),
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
                ])
        )
        .y_axis(
            Axis::default()
                .title("Amplitude (with time depth)")
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, 150.0])
                .labels(vec![
                    Span::from("0"),
                    Span::from("50"),
                    Span::from("100"),
                    Span::from("150"),
                ])
        );

    f.render_widget(chart, area);
}

fn draw_waterfall_status(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();
    let device_status = app.device_status.lock().unwrap();

    // Calculate statistics
    let total_frames = buffer.len();
    let fps = device_status.frames_per_second;

    // Find max amplitude in recent frames
    let mut max_amplitude = 0.0f32;
    let mut avg_amplitude = 0.0f32;
    let mut sample_count = 0;

    for frame in buffer.iter().rev().take(10) {
        for sc in &frame.subcarriers {
            max_amplitude = max_amplitude.max(sc.amplitude);
            avg_amplitude += sc.amplitude;
            sample_count += 1;
        }
    }

    if sample_count > 0 {
        avg_amplitude /= sample_count as f32;
    }

    let status_text = vec![
        Line::from(vec![
            Span::raw("Frames: "),
            Span::styled(format!("{}", total_frames), Style::default().fg(Color::Yellow)),
            Span::raw(" | FPS: "),
            Span::styled(format!("{:.1}", fps), Style::default().fg(Color::Green)),
            Span::raw(" | Max Amp: "),
            Span::styled(format!("{:.1}", max_amplitude), Style::default().fg(Color::Red)),
            Span::raw(" | Avg: "),
            Span::styled(format!("{:.1}", avg_amplitude), Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::raw("Controls: "),
            Span::styled("Space", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw(" = Pause | "),
            Span::styled("R", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw(" = Reset | "),
            Span::styled("+/-", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw(" = Zoom | "),
            Span::styled("←→", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw(" = Time window"),
        ]),
    ];

    let status_widget = Paragraph::new(status_text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Magenta)),
        );

    f.render_widget(status_widget, area);
}
