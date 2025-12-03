use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols,
    text::{Line, Span},
    widgets::{Axis, Block, Borders, Chart, Dataset, GraphType, Gauge, Paragraph},
    Frame,
};

use crate::app::App;

/// Tab 7: Human Activity Recognition
pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),  // Current activity
            Constraint::Length(10), // Vitals
            Constraint::Min(0),     // Movement heatmap
        ])
        .split(area);

    // Current detected activity
    draw_current_activity(f, app, chunks[0]);

    // Vital signs
    draw_vitals(f, app, chunks[1]);

    // Movement heatmap
    draw_heatmap(f, app, chunks[2]);
}

fn draw_current_activity(f: &mut Frame, app: &App, area: Rect) {
    let activity = Paragraph::new(vec![
        Line::from(vec![
            Span::raw("Current Activity: "),
            Span::styled(
                "WALKING",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::raw("Confidence: "),
            Span::styled("94.3%", Style::default().fg(Color::Cyan)),
        ]),
    ])
    .block(
        Block::default()
            .title("Detected Action")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)),
    )
    .alignment(ratatui::layout::Alignment::Center);

    f.render_widget(activity, area);
}

fn draw_vitals(f: &mut Frame, app: &App, area: Rect) {
    let vitals_text = vec![
        Line::from(vec![Span::styled(
            "Vital Signs Estimation",
            Style::default().add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Breathing Rate:    "),
            Span::styled("16 breaths/min", Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::raw("Heart Rate:        "),
            Span::styled("72 bpm (estimated)", Style::default().fg(Color::Yellow)),
        ]),
        Line::from(vec![
            Span::raw("Occupancy Count:   "),
            Span::styled("1 person (95%)", Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::raw("Gait Pattern:      "),
            Span::styled("Normal", Style::default().fg(Color::Green)),
        ]),
    ];

    let vitals = Paragraph::new(vitals_text)
        .block(Block::default().title("Vitals").borders(Borders::ALL))
        .alignment(ratatui::layout::Alignment::Left);

    f.render_widget(vitals, area);
}

fn draw_heatmap(f: &mut Frame, app: &App, area: Rect) {
    // ASCII heatmap representation
    let heatmap_text = vec![
        Line::from("Movement Heatmap (Last 60 seconds):"),
        Line::from(""),
        Line::from(Span::styled(
            "  ░░░░░░░░░░░░▓▓▓▓▓▓▓▓░░░░░░░░░░░░",
            Style::default().fg(Color::Blue),
        )),
        Line::from(Span::styled(
            "  ░░░░░░░░░░░░████████░░░░░░░░░░░░",
            Style::default().fg(Color::Cyan),
        )),
        Line::from(Span::styled(
            "  ░░░░░░░░░░░░████████░░░░░░░░░░░░",
            Style::default().fg(Color::Green),
        )),
        Line::from(Span::styled(
            "  ░░░░░░░░░░░░████████░░░░░░░░░░░░",
            Style::default().fg(Color::Yellow),
        )),
        Line::from(Span::styled(
            "  ░░░░░░░░░░░░▓▓▓▓▓▓▓▓░░░░░░░░░░░░",
            Style::default().fg(Color::Red),
        )),
        Line::from(""),
        Line::from("Legend: ░ Low activity  ▓ Medium  █ High activity"),
    ];

    let heatmap = Paragraph::new(heatmap_text)
        .block(
            Block::default()
                .title("Movement Heatmap")
                .borders(Borders::ALL),
        )
        .alignment(ratatui::layout::Alignment::Center);

    f.render_widget(heatmap, area);
}
