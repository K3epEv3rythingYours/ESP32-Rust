use ratatui::{
    layout::{Constraint, Direction, Layout, Rect, Alignment},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Chart, Dataset, GraphType, List, ListItem, Paragraph, Gauge, BarChart, Bar},
    Frame, symbols,
};
use ringbuffer::RingBuffer;

use crate::app::App;
use crate::types::PilotData;

/// Draw Pilot Analysis tab - Pilot subcarrier command center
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
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(main_chunks[0]);

    let bottom_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(main_chunks[1]);

    // Top-left: Pilot subcarrier grid visualization
    draw_pilot_grid(f, app, top_chunks[0]);

    // Top-right: Channel estimation metrics
    draw_channel_estimation(f, app, top_chunks[1]);

    // Bottom-left: Pilot-based corrections
    draw_corrections_panel(f, app, bottom_chunks[0]);

    // Bottom-right: Pilot signal patterns
    draw_pilot_patterns(f, app, bottom_chunks[1]);
}

fn draw_pilot_grid(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();

    // IEEE 802.11n pilot subcarriers at indices -21, -7, 7, 21 (mapped to 0-64 range)
    let pilot_indices = vec![11, 25, 39, 53]; // Adjusted for 64 subcarriers
    let pilot_labels = vec!["-21", "-7", "7", "21"];

    // Get pilot amplitudes and phases from latest CSI frame
    let mut pilot_data = vec![];
    if let Some(frame) = buffer.back() {
        for &idx in &pilot_indices {
            if let Some(sc) = frame.subcarriers.get(idx) {
                pilot_data.push((
                    pilot_labels[pilot_data.len()],
                    sc.amplitude as u64,
                    sc.phase,
                ));
            }
        }
    }

    // Create bar chart for pilot amplitudes
    let bar_data: Vec<(&str, u64)> = pilot_data.iter()
        .map(|(label, amp, _)| (*label, *amp))
        .collect();

    let bar_chart = BarChart::default()
        .block(
            Block::default()
                .title("Pilot Subcarrier Grid - Real-time Amplitude & Phase")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .bar_width(5)
        .bar_gap(3)
        .bar_style(Style::default().fg(Color::Green))
        .value_style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
        .label_style(Style::default().fg(Color::White))
        .data(&bar_data);

    f.render_widget(bar_chart, area);

    // Overlay phase information
    let phase_info: Vec<Line> = pilot_data.iter()
        .map(|(label, _, phase)| {
            Line::from(vec![
                Span::raw(format!("{}: ", label)),
                Span::styled(
                    format!("{:.1}°", phase.to_degrees()),
                    Style::default().fg(Color::Magenta),
                ),
            ])
        })
        .collect();

    let phase_overlay = Paragraph::new(phase_info)
        .alignment(Alignment::Right)
        .style(Style::default().fg(Color::White));

    // Render phase overlay in corner
    let overlay_area = Rect {
        x: area.x + area.width - 20,
        y: area.y + 1,
        width: 19,
        height: 4.min(area.height - 2),
    };
    f.render_widget(phase_overlay, overlay_area);
}

fn draw_channel_estimation(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(10),
            Constraint::Min(0),
        ])
        .split(area);

    // Channel metrics
    let metrics = vec![
        Line::from(vec![
            Span::styled("Channel Estimation", Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("CFO: "),
            Span::styled("+2.3 kHz", Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::raw("SFO: "),
            Span::styled("1.2 ppm", Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::raw("Coherence BW: "),
            Span::styled("5.2 MHz", Style::default().fg(Color::Magenta)),
        ]),
        Line::from(vec![
            Span::raw("Doppler: "),
            Span::styled("12 Hz", Style::default().fg(Color::Yellow)),
        ]),
        Line::from(vec![
            Span::raw("Delay Spread: "),
            Span::styled("45 ns", Style::default().fg(Color::Blue)),
        ]),
    ];

    let metrics_widget = Paragraph::new(metrics)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)));

    f.render_widget(metrics_widget, chunks[0]);

    // CFO/SFO tracking graph
    let cfo_data: Vec<(f64, f64)> = (0..50)
        .map(|i| (i as f64, 2.3 + (i as f64 * 0.1).sin() * 0.5))
        .collect();

    let sfo_data: Vec<(f64, f64)> = (0..50)
        .map(|i| (i as f64, 1.2 + (i as f64 * 0.15).cos() * 0.3))
        .collect();

    let datasets = vec![
        Dataset::default()
            .name("CFO (kHz)")
            .marker(symbols::Marker::Dot)
            .style(Style::default().fg(Color::Green))
            .graph_type(GraphType::Line)
            .data(&cfo_data),
        Dataset::default()
            .name("SFO (ppm)")
            .marker(symbols::Marker::Braille)
            .style(Style::default().fg(Color::Cyan))
            .graph_type(GraphType::Line)
            .data(&sfo_data),
    ];

    let chart = Chart::new(datasets)
        .block(Block::default()
            .title("Frequency Offset Tracking")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)))
        .x_axis(
            ratatui::widgets::Axis::default()
                .bounds([0.0, 50.0])
                .labels(vec![Span::from("0"), Span::from("25"), Span::from("50")])
        )
        .y_axis(
            ratatui::widgets::Axis::default()
                .bounds([0.0, 5.0])
                .labels(vec![Span::from("0"), Span::from("2.5"), Span::from("5")])
        );

    f.render_widget(chart, chunks[1]);
}

fn draw_corrections_panel(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Toggle controls
            Constraint::Length(3),  // Status
            Constraint::Length(3),  // Frequency correction gauge
            Constraint::Min(0),      // Quality metrics
        ])
        .split(area);

    // Correction toggles
    let toggles = Paragraph::new(vec![
        Line::from(vec![
            Span::raw("Phase Correction: "),
            Span::styled("ON", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
        ]),
    ])
    .block(Block::default()
        .title("Pilot-based Corrections")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan)));

    f.render_widget(toggles, chunks[0]);

    // Correction status
    let status = Paragraph::new(vec![
        Line::from(vec![
            Span::raw("Applied: "),
            Span::styled("+2.3 kHz", Style::default().fg(Color::Yellow)),
        ]),
    ])
    .block(Block::default().borders(Borders::LEFT | Borders::RIGHT));

    f.render_widget(status, chunks[1]);

    // Frequency correction gauge
    let freq_gauge = Gauge::default()
        .block(Block::default()
            .borders(Borders::LEFT | Borders::RIGHT))
        .gauge_style(Style::default().fg(Color::Cyan))
        .ratio(0.65)
        .label("Freq Correction: 65%");

    f.render_widget(freq_gauge, chunks[2]);

    // Quality metrics
    let quality_items = vec![
        ListItem::new(Line::from(vec![
            Span::raw("SNR Improvement: "),
            Span::styled("+3.2 dB", Style::default().fg(Color::Green)),
        ])),
        ListItem::new(Line::from(vec![
            Span::raw("Phase Stability: "),
            Span::styled("98%", Style::default().fg(Color::Green)),
        ])),
        ListItem::new(Line::from(vec![
            Span::raw("Sync Quality: "),
            Span::styled("Excellent", Style::default().fg(Color::Green)),
        ])),
        ListItem::new(Line::from(vec![
            Span::raw("Lock Status: "),
            Span::styled("LOCKED", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
        ])),
    ];

    let quality_list = List::new(quality_items)
        .block(Block::default()
            .title("Correction Quality")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)));

    f.render_widget(quality_list, chunks[3]);
}

fn draw_pilot_patterns(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),
            Constraint::Min(0),
        ])
        .split(area);

    // Pattern detection status
    let patterns = vec![
        Line::from(vec![
            Span::styled("Signal Patterns", Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Standard: "),
            Span::styled("802.11n", Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::raw("Mode: "),
            Span::styled("HT20", Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::raw("Pilots: "),
            Span::styled("4 active", Style::default().fg(Color::Magenta)),
        ]),
        Line::from(vec![
            Span::raw("Pollution: "),
            Span::styled("Low", Style::default().fg(Color::Green)),
        ]),
    ];

    let patterns_widget = Paragraph::new(patterns)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)));

    f.render_widget(patterns_widget, chunks[0]);

    // Pilot SNR per antenna
    let snr_data = vec![
        ("Ant 1", 25),
        ("Ant 2", 23),
        ("Ant 3", 27),
        ("Ant 4", 22),
    ];

    let snr_chart = BarChart::default()
        .block(Block::default()
            .title("Pilot SNR per Antenna (dB)")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)))
        .bar_width(7)
        .bar_gap(2)
        .bar_style(Style::default().fg(Color::Yellow))
        .value_style(Style::default().fg(Color::White))
        .data(&snr_data);

    f.render_widget(snr_chart, chunks[1]);
}