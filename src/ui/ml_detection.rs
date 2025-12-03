use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect, Alignment},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Gauge, Sparkline, Chart, Dataset, GraphType},
    Frame, symbols,
};
use ringbuffer::RingBuffer;
use chrono::Local;

use crate::app::App;

/// Tab 6: Machine Learning Detection - Real CSI-based motion detection
pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),  // Detection status
            Constraint::Length(10), // Motion intensity graph
            Constraint::Min(0),     // Detection history
        ])
        .split(area);

    // Top: Current motion detection status
    draw_detection_status(f, app, chunks[0]);

    // Middle: Motion intensity graph
    draw_motion_intensity(f, app, chunks[1]);

    // Bottom: Detection history and statistics
    draw_detection_history(f, app, chunks[2]);
}

fn draw_detection_status(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();

    // Calculate CSI amplitude variance for motion detection
    let mut variance = 0.0;
    let mut mean_amplitude = 0.0;
    let mut motion_detected = false;
    let mut confidence = 0.0;

    if buffer.len() >= 10 {
        // Get last 10 frames for variance calculation
        let frames: Vec<_> = buffer.iter().rev().take(10).collect();

        // Calculate mean amplitude across all subcarriers
        for frame in &frames {
            for sc in &frame.subcarriers {
                mean_amplitude += sc.amplitude;
            }
        }
        mean_amplitude /= (frames.len() * 64) as f32;

        // Calculate variance
        for frame in &frames {
            for sc in &frame.subcarriers {
                let diff = sc.amplitude - mean_amplitude;
                variance += diff * diff;
            }
        }
        variance /= (frames.len() * 64) as f32;

        // Motion detection threshold (adjust based on environment)
        let motion_threshold = 5.0;
        motion_detected = variance > motion_threshold;
        confidence = (variance / motion_threshold * 100.0).min(100.0);
    }

    let status_color = if motion_detected {
        Color::Red
    } else {
        Color::Green
    };

    let status_text = vec![
        Line::from(vec![Span::styled(
            "CSI-Based Motion Detection",
            Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Status: "),
            Span::styled(
                if motion_detected { "MOTION DETECTED" } else { "No Motion" },
                Style::default().fg(status_color).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::raw("Variance: "),
            Span::styled(
                format!("{:.2}", variance),
                Style::default().fg(Color::Cyan),
            ),
        ]),
        Line::from(vec![
            Span::raw("Confidence: "),
            Span::styled(
                format!("{:.1}%", confidence),
                Style::default().fg(if confidence > 70.0 { Color::Green } else { Color::Yellow }),
            ),
        ]),
    ];

    let status_widget = Paragraph::new(status_text)
        .block(
            Block::default()
                .title("Real-time Motion Detection")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(status_color)),
        )
        .alignment(Alignment::Center);

    f.render_widget(status_widget, area);
}

fn draw_motion_intensity(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();

    // Calculate motion intensity over time
    let mut intensity_data = vec![];
    let window_size = 5;

    if buffer.len() >= window_size {
        for i in 0..buffer.len().min(100) {
            if i + window_size <= buffer.len() {
                let window: Vec<_> = buffer.iter().skip(i).take(window_size).collect();

                // Calculate variance for this window
                let mut mean = 0.0;
                for frame in &window {
                    for sc in &frame.subcarriers {
                        mean += sc.amplitude;
                    }
                }
                mean /= (window.len() * 64) as f32;

                let mut var = 0.0;
                for frame in &window {
                    for sc in &frame.subcarriers {
                        let diff = sc.amplitude - mean;
                        var += diff * diff;
                    }
                }
                var /= (window.len() * 64) as f32;

                intensity_data.push((i as f64, var as f64));
            }
        }
    }

    if intensity_data.is_empty() {
        intensity_data.push((0.0, 0.0));
    }

    let dataset = Dataset::default()
        .name("Motion Intensity")
        .marker(symbols::Marker::Braille)
        .style(Style::default().fg(Color::Cyan))
        .graph_type(GraphType::Line)
        .data(&intensity_data);

    let chart = Chart::new(vec![dataset])
        .block(
            Block::default()
                .title("Motion Intensity Graph (CSI Variance)")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .x_axis(
            ratatui::widgets::Axis::default()
                .title("Time (frames)")
                .bounds([0.0, 100.0])
                .labels(vec![Span::from("0"), Span::from("50"), Span::from("100")])
        )
        .y_axis(
            ratatui::widgets::Axis::default()
                .title("Intensity")
                .bounds([0.0, 50.0])
                .labels(vec![Span::from("0"), Span::from("25"), Span::from("50")])
        );

    f.render_widget(chart, area);
}

fn draw_detection_history(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(area);

    let buffer = app.csi_buffer.lock().unwrap();

    // Build detection history based on variance changes
    let mut history_items = vec![];
    let mut prev_motion = false;
    let threshold = 5.0;

    if buffer.len() >= 20 {
        for i in (0..buffer.len().saturating_sub(10)).step_by(10) {
            let window: Vec<_> = buffer.iter().skip(i).take(10).collect();

            // Calculate variance for this window
            let mut mean = 0.0;
            for frame in &window {
                for sc in &frame.subcarriers {
                    mean += sc.amplitude;
                }
            }
            mean /= (window.len() * 64) as f32;

            let mut var = 0.0;
            for frame in &window {
                for sc in &frame.subcarriers {
                    let diff = sc.amplitude - mean;
                    var += diff * diff;
                }
            }
            var /= (window.len() * 64) as f32;

            let motion = var > threshold;
            if motion != prev_motion {
                let timestamp = Local::now().format("%H:%M:%S").to_string();
                if motion {
                    history_items.push(ListItem::new(Line::from(vec![
                        Span::styled(
                            format!("[{}] ", timestamp),
                            Style::default().fg(Color::Gray),
                        ),
                        Span::styled(
                            "Motion START",
                            Style::default().fg(Color::Red),
                        ),
                        Span::raw(format!(" (var: {:.1})", var)),
                    ])));
                } else {
                    history_items.push(ListItem::new(Line::from(vec![
                        Span::styled(
                            format!("[{}] ", timestamp),
                            Style::default().fg(Color::Gray),
                        ),
                        Span::styled(
                            "Motion END",
                            Style::default().fg(Color::Green),
                        ),
                        Span::raw(format!(" (var: {:.1})", var)),
                    ])));
                }
                prev_motion = motion;
            }
        }
    }

    if history_items.is_empty() {
        history_items.push(ListItem::new(Line::from("Waiting for motion events...")));
    }

    let history_list = List::new(history_items)
        .block(
            Block::default()
                .title("Detection History")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        );

    f.render_widget(history_list, chunks[0]);

    // Right: Statistics
    let total_frames = buffer.len();
    let stats_text = vec![
        Line::from(vec![Span::styled(
            "Statistics",
            Style::default().add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Frames: "),
            Span::styled(
                format!("{}", total_frames),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(vec![
            Span::raw("Threshold: "),
            Span::styled(
                format!("{:.1}", threshold),
                Style::default().fg(Color::Cyan),
            ),
        ]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Algorithm:",
            Style::default().fg(Color::Gray),
        )]),
        Line::from("CSI Amplitude"),
        Line::from("Variance"),
    ];

    let stats_widget = Paragraph::new(stats_text)
        .block(
            Block::default()
                .title("Detection Config")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        );

    f.render_widget(stats_widget, chunks[1]);
}
