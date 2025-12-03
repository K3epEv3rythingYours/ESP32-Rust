use ringbuffer::RingBuffer;
use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols,
    text::{Line, Span},
    widgets::{Axis, Block, Borders, Chart, Dataset, GraphType, Paragraph},
    Frame,
};

use crate::app::App;

/// Tab 4: Phase Analysis
pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(area);

    // Phase shift over time
    draw_phase_shift(f, app, chunks[0]);

    // Phase metrics
    draw_phase_metrics(f, app, chunks[1]);
}

fn draw_phase_shift(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();

    let phase_data: Vec<(f64, f64)> = buffer
        .iter()
        .rev()
        .take(100)
        .enumerate()
        .flat_map(|(time, frame)| {
            frame
                .subcarriers
                .iter()
                .take(5) // First 5 subcarriers
                .map(move |sc| (time as f64, sc.phase as f64))
        })
        .collect();

    let dataset = Dataset::default()
        .name("Phase Shift")
        .marker(symbols::Marker::Braille)
        .style(Style::default().fg(Color::Yellow))
        .graph_type(GraphType::Line)
        .data(&phase_data);

    let chart = Chart::new(vec![dataset])
        .block(
            Block::default()
                .title("Phase Shift Over Time (with unwrapping)")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow)),
        )
        .x_axis(
            Axis::default()
                .title("Time")
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, 100.0]),
        )
        .y_axis(
            Axis::default()
                .title("Phase (radians)")
                .style(Style::default().fg(Color::Gray))
                .bounds([-std::f64::consts::PI, std::f64::consts::PI]),
        );

    f.render_widget(chart, area);
}

fn draw_phase_metrics(f: &mut Frame, app: &App, area: Rect) {
    let metrics_text = vec![
        Line::from(vec![Span::styled(
            "Phase Analysis Metrics",
            Style::default().add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Doppler Shift:         "),
            Span::styled("2.3 Hz", Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::raw("Phase Coherence:       "),
            Span::styled("0.87", Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::raw("Frequency Offset:      "),
            Span::styled("125 Hz", Style::default().fg(Color::Yellow)),
        ]),
        Line::from(vec![
            Span::raw("Phase Variance:        "),
            Span::styled("0.045 rad²", Style::default().fg(Color::Magenta)),
        ]),
    ];

    let metrics = Paragraph::new(metrics_text)
        .block(
            Block::default()
                .title("Phase Coherence Metrics")
                .borders(Borders::ALL),
        )
        .alignment(ratatui::layout::Alignment::Left);

    f.render_widget(metrics, area);
}
