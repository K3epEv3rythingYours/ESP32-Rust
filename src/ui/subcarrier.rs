use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Table, Row},
    Frame,
};

use crate::app::App;

/// Tab 5: Subcarrier Analysis & Control
pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(area);

    // Left: Subcarrier selection grid
    draw_subcarrier_grid(f, app, chunks[0]);

    // Right: Subcarrier controls
    draw_subcarrier_controls(f, app, chunks[1]);
}

fn draw_subcarrier_grid(f: &mut Frame, app: &App, area: Rect) {
    let mut grid_lines = vec![Line::from(vec![Span::styled(
        "Subcarrier Selection Grid (1-64)",
        Style::default().add_modifier(Modifier::BOLD),
    )])];

    // Create 8x8 grid of checkboxes
    for row in 0..8 {
        let mut line_spans = vec![];
        for col in 0..8 {
            let sc_num = row * 8 + col + 1;
            let checked = sc_num % 3 == 0; // Example selection
            let checkbox = if checked { "[✓]" } else { "[ ]" };
            line_spans.push(Span::styled(
                format!("{}{:2} ", checkbox, sc_num),
                if checked {
                    Style::default().fg(Color::Green)
                } else {
                    Style::default().fg(Color::Gray)
                },
            ));
        }
        grid_lines.push(Line::from(line_spans));
    }

    let grid = Paragraph::new(grid_lines)
        .block(
            Block::default()
                .title("Subcarrier Selection")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Blue)),
        )
        .alignment(ratatui::layout::Alignment::Left);

    f.render_widget(grid, area);
}

fn draw_subcarrier_controls(f: &mut Frame, app: &App, area: Rect) {
    let control_text = vec![
        Line::from(vec![Span::styled(
            "Subcarrier Controls",
            Style::default().add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from("Amplitude Threshold:"),
        Line::from(Span::styled(
            "  [====================] 75%",
            Style::default().fg(Color::Cyan),
        )),
        Line::from(""),
        Line::from("Noise Floor Adjustment:"),
        Line::from(Span::styled(
            "  [============        ] -65 dBm",
            Style::default().fg(Color::Yellow),
        )),
        Line::from(""),
        Line::from(vec![
            Span::raw("Pilot Subcarriers:     "),
            Span::styled("7, 21, 43, 57", Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::raw("Null Subcarriers:      "),
            Span::styled("0, 32, 64", Style::default().fg(Color::Red)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Selected Count:        "),
            Span::styled("21 / 64", Style::default().fg(Color::Magenta)),
        ]),
    ];

    let controls = Paragraph::new(control_text)
        .block(
            Block::default()
                .title("Controls & Settings")
                .borders(Borders::ALL),
        )
        .alignment(ratatui::layout::Alignment::Left);

    f.render_widget(controls, area);
}
