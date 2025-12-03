use ratatui::{
    layout::{Constraint, Direction, Layout, Rect, Alignment},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Chart, Dataset, GraphType, List, ListItem, Paragraph, Gauge, Sparkline},
    Frame, symbols,
};
use ringbuffer::RingBuffer;

use crate::app::App;
use crate::types::{VitalSigns, SleepStage};

/// Draw Vital Signs Monitor tab - Biometric extraction engine
pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(50),
            Constraint::Percentage(50),
        ])
        .split(area);

    let top_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(main_chunks[0]);

    let bottom_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(main_chunks[1]);

    // Top-left: Breathing rate tracker
    draw_breathing_rate(f, app, top_chunks[0]);

    // Top-right: Heart rate estimation
    draw_heart_rate(f, app, top_chunks[1]);

    // Bottom-left: Gait analysis
    draw_gait_analysis(f, app, bottom_chunks[0]);

    // Bottom-right: Sleep monitoring
    draw_sleep_monitoring(f, app, bottom_chunks[1]);
}

fn draw_breathing_rate(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),   // Current rate display
            Constraint::Percentage(60), // Waveform
            Constraint::Min(0),      // Alerts
        ])
        .split(area);

    // Current breathing rate display
    let rate_display = vec![
        Line::from(vec![
            Span::styled("Breathing Rate", Style::default().add_modifier(Modifier::BOLD).fg(Color::Cyan)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("16", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
                .add_modifier(Modifier::ITALIC)),
            Span::raw(" BPM"),
        ]),
        Line::from(vec![
            Span::raw("Normal: "),
            Span::styled("12-20 BPM", Style::default().fg(Color::Gray)),
        ]),
        Line::from(vec![
            Span::raw("Pattern: "),
            Span::styled("Regular", Style::default().fg(Color::Green)),
        ]),
    ];

    let rate_widget = Paragraph::new(rate_display)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)))
        .alignment(Alignment::Center);

    f.render_widget(rate_widget, chunks[0]);

    // Breathing waveform
    let breathing_data: Vec<(f64, f64)> = (0..100)
        .map(|i| {
            let t = i as f64 * 0.1;
            (i as f64, 50.0 + 30.0 * (t * 0.3).sin() + 10.0 * (t * 1.5).sin())
        })
        .collect();

    let dataset = Dataset::default()
        .name("Breathing Pattern")
        .marker(symbols::Marker::Braille)
        .style(Style::default().fg(Color::Cyan))
        .graph_type(GraphType::Line)
        .data(&breathing_data);

    let chart = Chart::new(vec![dataset])
        .block(Block::default()
            .title("Real-time Breathing Waveform (8-30 BPM)")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)))
        .x_axis(
            ratatui::widgets::Axis::default()
                .bounds([0.0, 100.0])
                .labels(vec![Span::from("0s"), Span::from("5s"), Span::from("10s")])
        )
        .y_axis(
            ratatui::widgets::Axis::default()
                .bounds([0.0, 100.0])
                .labels(vec![Span::from("Inhale"), Span::from("Exhale")])
        );

    f.render_widget(chart, chunks[1]);

    // Breathing alerts
    let alerts = vec![
        ListItem::new(Line::from(vec![
            Span::styled("✓", Style::default().fg(Color::Green)),
            Span::raw(" Breathing normal"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled("ℹ", Style::default().fg(Color::Blue)),
            Span::raw(" Deep breath detected"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled("⚠", Style::default().fg(Color::Yellow)),
            Span::raw(" Slight irregularity"),
        ])),
    ];

    let alerts_list = List::new(alerts)
        .block(Block::default()
            .title("Alerts")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)));

    f.render_widget(alerts_list, chunks[2]);
}

fn draw_heart_rate(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),   // Current rate
            Constraint::Length(5),   // HRV
            Constraint::Length(3),   // Stress gauge
            Constraint::Min(0),      // ECG-like waveform
        ])
        .split(area);

    // Heart rate display
    let hr_display = vec![
        Line::from(vec![
            Span::styled("Heart Rate", Style::default().add_modifier(Modifier::BOLD).fg(Color::Red)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("72", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
                .add_modifier(Modifier::ITALIC)),
            Span::raw(" BPM"),
        ]),
        Line::from(vec![
            Span::raw("When still: "),
            Span::styled("Active", Style::default().fg(Color::Green)),
        ]),
    ];

    let hr_widget = Paragraph::new(hr_display)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Red)))
        .alignment(Alignment::Center);

    f.render_widget(hr_widget, chunks[0]);

    // Heart Rate Variability
    let hrv_data = vec![65, 68, 72, 70, 73, 71, 72, 74, 69, 72];
    let hrv_sparkline = Sparkline::default()
        .block(Block::default()
            .title("HRV Pattern")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Red)))
        .data(&hrv_data)
        .style(Style::default().fg(Color::Yellow));

    f.render_widget(hrv_sparkline, chunks[1]);

    // Stress level gauge
    let stress_gauge = Gauge::default()
        .block(Block::default()
            .title("Stress Level")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Red)))
        .gauge_style(Style::default().fg(Color::Yellow))
        .ratio(0.35)
        .label("35%");

    f.render_widget(stress_gauge, chunks[2]);

    // Micro-motion ECG-like visualization
    let ecg_data: Vec<(f64, f64)> = (0..200)
        .map(|i| {
            let t = i as f64 * 0.01;
            let value = if i % 50 < 5 {
                80.0 // P wave
            } else if i % 50 < 10 {
                50.0 // PR segment
            } else if i % 50 == 15 {
                100.0 // QRS complex
            } else if i % 50 < 25 {
                50.0 // ST segment
            } else if i % 50 < 35 {
                65.0 // T wave
            } else {
                50.0 // Baseline
            };
            (i as f64, value)
        })
        .collect();

    let ecg_dataset = Dataset::default()
        .marker(symbols::Marker::Braille)
        .style(Style::default().fg(Color::Red))
        .graph_type(GraphType::Line)
        .data(&ecg_data);

    let ecg_chart = Chart::new(vec![ecg_dataset])
        .block(Block::default()
            .title("Micro-motion Detection (60-100 BPM)")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Red)))
        .x_axis(
            ratatui::widgets::Axis::default()
                .bounds([0.0, 200.0])
                .labels(Vec::<Span>::new())
        )
        .y_axis(
            ratatui::widgets::Axis::default()
                .bounds([0.0, 100.0])
                .labels(Vec::<Span>::new())
        );

    f.render_widget(ecg_chart, chunks[3]);
}

fn draw_gait_analysis(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(10), // Metrics
            Constraint::Min(0),     // Gait pattern visualization
        ])
        .split(area);

    // Gait metrics
    let gait_metrics = vec![
        Line::from(vec![
            Span::styled("Gait Analysis", Style::default().add_modifier(Modifier::BOLD).fg(Color::Green)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Walking Speed: "),
            Span::styled("1.2 m/s", Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::raw("Step Frequency: "),
            Span::styled("110 steps/min", Style::default().fg(Color::Yellow)),
        ]),
        Line::from(vec![
            Span::raw("Gait Symmetry: "),
            Span::styled("94%", Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::raw("Fall Risk: "),
            Span::styled("Low", Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::raw("Person ID: "),
            Span::styled("User_A (87% match)", Style::default().fg(Color::Magenta)),
        ]),
    ];

    let metrics_widget = Paragraph::new(gait_metrics)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Green)));

    f.render_widget(metrics_widget, chunks[0]);

    // Gait pattern visualization
    let left_foot: Vec<(f64, f64)> = (0..50)
        .map(|i| (i as f64, 50.0 + 30.0 * ((i as f64 * 0.2).sin()).abs()))
        .collect();

    let right_foot: Vec<(f64, f64)> = (0..50)
        .map(|i| (i as f64, 50.0 + 30.0 * ((i as f64 * 0.2 + std::f64::consts::PI).sin()).abs()))
        .collect();

    let datasets = vec![
        Dataset::default()
            .name("Left Foot")
            .marker(symbols::Marker::Dot)
            .style(Style::default().fg(Color::Blue))
            .graph_type(GraphType::Line)
            .data(&left_foot),
        Dataset::default()
            .name("Right Foot")
            .marker(symbols::Marker::Dot)
            .style(Style::default().fg(Color::Red))
            .graph_type(GraphType::Line)
            .data(&right_foot),
    ];

    let gait_chart = Chart::new(datasets)
        .block(Block::default()
            .title("Gait Pattern Analysis")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Green)))
        .x_axis(
            ratatui::widgets::Axis::default()
                .title("Time (s)")
                .bounds([0.0, 50.0])
                .labels(vec![Span::from("0"), Span::from("2.5"), Span::from("5")])
        )
        .y_axis(
            ratatui::widgets::Axis::default()
                .title("Amplitude")
                .bounds([0.0, 100.0])
                .labels(vec![Span::from("0"), Span::from("50"), Span::from("100")])
        );

    f.render_widget(gait_chart, chunks[1]);
}

fn draw_sleep_monitoring(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),  // Current sleep stage
            Constraint::Length(5),  // Sleep quality gauge
            Constraint::Min(0),     // Movement timeline
        ])
        .split(area);

    // Sleep stage display
    let sleep_stage = vec![
        Line::from(vec![
            Span::styled("Sleep Monitoring", Style::default().add_modifier(Modifier::BOLD).fg(Color::Magenta)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Stage: "),
            Span::styled("Light Sleep", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::raw("Duration: "),
            Span::styled("45 min", Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::raw("Movement: "),
            Span::styled("Minimal", Style::default().fg(Color::Green)),
        ]),
    ];

    let sleep_widget = Paragraph::new(sleep_stage)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Magenta)));

    f.render_widget(sleep_widget, chunks[0]);

    // Sleep quality gauge
    let quality_gauge = Gauge::default()
        .block(Block::default()
            .title("Sleep Quality Score")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Magenta)))
        .gauge_style(Style::default().fg(Color::Green))
        .ratio(0.82)
        .label("82%");

    f.render_widget(quality_gauge, chunks[1]);

    // Sleep stages timeline
    let stages = vec![
        ListItem::new(Line::from(vec![
            Span::styled("22:00", Style::default().fg(Color::Gray)),
            Span::raw(" "),
            Span::styled("█████", Style::default().fg(Color::Yellow)),
            Span::raw(" Awake"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled("22:30", Style::default().fg(Color::Gray)),
            Span::raw(" "),
            Span::styled("█████████", Style::default().fg(Color::Cyan)),
            Span::raw(" Light Sleep"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled("23:15", Style::default().fg(Color::Gray)),
            Span::raw(" "),
            Span::styled("███████", Style::default().fg(Color::Blue)),
            Span::raw(" Deep Sleep"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled("01:00", Style::default().fg(Color::Gray)),
            Span::raw(" "),
            Span::styled("████", Style::default().fg(Color::Magenta)),
            Span::raw(" REM Sleep"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled("02:30", Style::default().fg(Color::Gray)),
            Span::raw(" "),
            Span::styled("██████████", Style::default().fg(Color::Cyan)),
            Span::raw(" Light Sleep"),
        ])),
        ListItem::new(Line::from("")),
        ListItem::new(Line::from(vec![
            Span::styled("Snoring: ", Style::default().fg(Color::Yellow)),
            Span::raw("Not detected"),
        ])),
    ];

    let timeline_list = List::new(stages)
        .block(Block::default()
            .title("Sleep Stages Timeline")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Magenta)));

    f.render_widget(timeline_list, chunks[2]);
}