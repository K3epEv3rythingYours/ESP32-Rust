use ringbuffer::RingBuffer;
use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols,
    text::{Line, Span},
    widgets::{Axis, Block, Borders, Chart, Dataset, GraphType, List, ListItem, Paragraph},
    Frame,
};

use crate::app::App;

/// Draw Dashboard tab (4-panel grid)
pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let top_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[0]);

    let bottom_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[1]);

    // Top-left: Waterfall plot
    draw_waterfall(f, app, top_chunks[0]);

    // Top-right: RSSI history
    draw_rssi_history(f, app, top_chunks[1]);

    // Bottom-left: Device statistics
    draw_statistics(f, app, bottom_chunks[0]);

    // Bottom-right: Detection alerts
    draw_alerts(f, app, bottom_chunks[1]);
}

fn draw_waterfall(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();

    // Prepare waterfall data (time vs frequency vs amplitude)
    let mut all_data: Vec<Vec<(f64, f64)>> = vec![];
    let mut colors = vec![];

    if (*buffer).len() > 0 {
        // Take last 50 frames for waterfall
        let frames: Vec<_> = (*buffer).iter().rev().take(50).collect();

        for (time_idx, frame) in frames.iter().enumerate() {
            let data: Vec<(f64, f64)> = frame
                .subcarriers
                .iter()
                .enumerate()
                .map(|(idx, sc)| (idx as f64, sc.amplitude as f64 * (50 - time_idx) as f64 / 50.0))
                .collect();

            let color = match time_idx {
                0..=10 => Color::Red,
                11..=25 => Color::Yellow,
                _ => Color::Blue,
            };

            all_data.push(data);
            colors.push(color);
        }
    }

    let datasets: Vec<Dataset> = all_data
        .iter()
        .zip(colors.iter())
        .map(|(data, &color)| {
            Dataset::default()
                .marker(symbols::Marker::Braille)
                .style(Style::default().fg(color))
                .graph_type(GraphType::Line)
                .data(data)
        })
        .collect();

    let chart = Chart::new(datasets)
        .block(
            Block::default()
                .title("Real-time CSI Waterfall (Time × Frequency × Amplitude)")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .x_axis(
            Axis::default()
                .title("Subcarrier Index")
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, 64.0])
                .labels(vec![Span::from("0"), Span::from("32"), Span::from("64")]),
        )
        .y_axis(
            Axis::default()
                .title("Amplitude")
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, 100.0])
                .labels(vec![Span::from("0"), Span::from("50"), Span::from("100")]),
        );

    f.render_widget(chart, area);
}

fn draw_rssi_history(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();

    // Prepare RSSI history data (last 60 samples)
    let rssi_data: Vec<(f64, f64)> = buffer
        .iter()
        .rev()
        .take(60)
        .enumerate()
        .map(|(i, frame)| (i as f64, frame.rssi as f64))
        .collect();

    let dataset = Dataset::default()
        .name("RSSI (dBm)")
        .marker(symbols::Marker::Braille)
        .style(Style::default().fg(Color::Green))
        .graph_type(GraphType::Line)
        .data(&rssi_data);

    let chart = Chart::new(vec![dataset])
        .block(
            Block::default()
                .title("RSSI History (Last 60 seconds)")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .x_axis(
            Axis::default()
                .title("Time (samples)")
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, 60.0])
                .labels(vec![Span::from("60s ago"), Span::from("30s ago"), Span::from("Now")]),
        )
        .y_axis(
            Axis::default()
                .title("RSSI (dBm)")
                .style(Style::default().fg(Color::Gray))
                .bounds([-100.0, -20.0])
                .labels(vec![Span::from("-100"), Span::from("-60"), Span::from("-20")]),
        );

    f.render_widget(chart, area);
}

fn draw_statistics(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();
    let status = app.device_status.lock().unwrap();

    let stats_text = vec![
        Line::from(vec![
            Span::styled("Device Statistics", Style::default().add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Packets Received: "),
            Span::styled(
                format!("{}", (*buffer).len()),
                Style::default().fg(Color::Green),
            ),
        ]),
        Line::from(vec![
            Span::raw("Frames/Second:    "),
            Span::styled(
                format!("{:.2} FPS", status.frames_per_second),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(vec![
            Span::raw("Error Rate:       "),
            Span::styled(
                format!("{:.2}%", status.error_rate * 100.0),
                Style::default().fg(if status.error_rate > 0.05 {
                    Color::Red
                } else {
                    Color::Green
                }),
            ),
        ]),
        Line::from(vec![
            Span::raw("Buffer Size:      "),
            Span::styled(
                format!("{}/10000", (*buffer).len()),
                Style::default().fg(Color::Cyan),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Last RSSI:        "),
            Span::styled(
                format!("{} dBm", (*buffer).back().map_or(0, |f| f.rssi)),
                Style::default().fg(Color::Magenta),
            ),
        ]),
        Line::from(vec![
            Span::raw("Channel:          "),
            Span::styled(
                format!("{}", (*buffer).back().map_or(0, |f| f.channel)),
                Style::default().fg(Color::Blue),
            ),
        ]),
        Line::from(vec![
            Span::raw("Bandwidth:        "),
            Span::styled(
                format!("{:?}", (*buffer).back().map(|f| f.bandwidth)),
                Style::default().fg(Color::White),
            ),
        ]),
    ];

    let stats = Paragraph::new(stats_text)
        .block(
            Block::default()
                .title("Device Statistics")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .alignment(ratatui::layout::Alignment::Left);

    f.render_widget(stats, area);
}

fn draw_alerts(f: &mut Frame, app: &App, area: Rect) {
    let alerts = vec![
        ListItem::new(Line::from(vec![
            Span::styled("[INFO] ", Style::default().fg(Color::Blue)),
            Span::raw("CSI collection started"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled("[DETECTION] ", Style::default().fg(Color::Green)),
            Span::raw("Motion detected at 14:32:15"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled("[WARNING] ", Style::default().fg(Color::Yellow)),
            Span::raw("Signal quality degraded"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled("[INFO] ", Style::default().fg(Color::Blue)),
            Span::raw("Kalman filter enabled"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled("[DETECTION] ", Style::default().fg(Color::Green)),
            Span::raw("Walking pattern identified"),
        ])),
    ];

    let alerts_list = List::new(alerts)
        .block(
            Block::default()
                .title("Detection Alerts Feed")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .style(Style::default().fg(Color::White));

    f.render_widget(alerts_list, area);
}
