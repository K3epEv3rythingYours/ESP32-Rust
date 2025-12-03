use ringbuffer::RingBuffer;
use ratatui::{
    backend::Backend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Tabs, Gauge},
    Frame,
};

use crate::app::App;
use crate::types::Tab;

pub mod dashboard;
pub mod constellation;
pub mod waterfall;
pub mod phase;
pub mod subcarrier;
pub mod ml_detection;
pub mod signal;
pub mod network;
pub mod room_vision;
pub mod pilot_analysis;

/// Main UI drawing function
pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4), // Tabs (increased for 12 tabs)
            Constraint::Min(0),    // Content
            Constraint::Length(3), // Status bar
        ])
        .split(f.size());

    // Draw tabs
    draw_tabs(f, app, chunks[0]);

    // Draw current tab content
    match app.current_tab {
        Tab::Dashboard => dashboard::draw(f, app, chunks[1]),
        Tab::Constellation => constellation::draw(f, app, chunks[1]),
        Tab::Waterfall3D => waterfall::draw(f, app, chunks[1]),
        Tab::PhaseAnalysis => phase::draw(f, app, chunks[1]),
        Tab::SubcarrierControl => subcarrier::draw(f, app, chunks[1]),
        Tab::MLDetection => ml_detection::draw(f, app, chunks[1]),
        Tab::SignalProcessing => signal::draw(f, app, chunks[1]),
        Tab::NetworkAnalysis => network::draw(f, app, chunks[1]),
        Tab::RoomVision => room_vision::draw(f, app, chunks[1]),
        Tab::PilotAnalysis => pilot_analysis::draw(f, app, chunks[1]),
    }

    // Draw status bar
    draw_status_bar(f, app, chunks[2]);
}

fn draw_tabs(f: &mut Frame, app: &App, area: Rect) {
    let tab_names: Vec<&str> = Tab::all().iter().map(|t| t.name()).collect();
    let tabs = Tabs::new(tab_names)
        .block(Block::default().borders(Borders::ALL).title("ESP32 CSI Analyzer"))
        .select(Tab::all().iter().position(|&t| t == app.current_tab).unwrap())
        .style(Style::default().fg(Color::Cyan))
        .highlight_style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .bg(Color::Blue)
                .fg(Color::White),
        );
    f.render_widget(tabs, area);
}

fn draw_status_bar(f: &mut Frame, app: &App, area: Rect) {
    let status = app.device_status.lock().unwrap();
    let buffer = app.csi_buffer.lock().unwrap();

    // Split status bar into sections
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(30),    // Status text
            Constraint::Length(30), // RSSI meter
            Constraint::Length(20), // Help text
        ])
        .split(area);

    // Get latest RSSI from buffer
    let latest_rssi = buffer.iter().rev().next().map(|f| f.rssi).unwrap_or(-90);
    let rssi_normalized = ((latest_rssi + 100) as f32 / 50.0).max(0.0).min(1.0);

    // Main status text
    let status_text = if status.connected {
        format!(
            " ESP32-C3 | {} | {:.1} FPS | {} frames {} ",
            status.port,
            status.frames_per_second,
            (*buffer).len(),
            if app.paused { "[PAUSED]" } else { "[LIVE]" }
        )
    } else {
        " Not Connected | Waiting for ESP32... ".to_string()
    };

    let status_widget = Paragraph::new(status_text)
        .style(Style::default().bg(Color::Black).fg(Color::Cyan))
        .alignment(Alignment::Left)
        .block(Block::default().borders(Borders::ALL).title("Status"));

    // RSSI meter with color coding
    let rssi_color = match latest_rssi {
        r if r > -60 => Color::Green,
        r if r > -70 => Color::Yellow,
        r if r > -80 => Color::Magenta,
        _ => Color::Red,
    };

    let rssi_gauge = Gauge::default()
        .block(Block::default().borders(Borders::ALL).title(format!("RSSI: {} dBm", latest_rssi)))
        .gauge_style(Style::default().fg(rssi_color).bg(Color::Black))
        .ratio(rssi_normalized as f64);

    // Help text
    let help_text = " F1-F12:Tab | Q:Quit | E:Export ";
    let help_widget = Paragraph::new(help_text)
        .style(Style::default().bg(Color::DarkGray).fg(Color::White))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).title("Help"));

    f.render_widget(status_widget, chunks[0]);
    f.render_widget(rssi_gauge, chunks[1]);
    f.render_widget(help_widget, chunks[2]);
}
