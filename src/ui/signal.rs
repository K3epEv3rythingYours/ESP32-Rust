use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols,
    text::{Line, Span},
    widgets::{Axis, Block, Borders, Chart, Dataset, GraphType, Paragraph},
    Frame,
};
use ringbuffer::RingBuffer;

use crate::app::App;

/// Tab 8: Signal Processing
pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(12), Constraint::Min(0)])
        .split(area);

    // Top: Filter controls
    draw_filter_controls(f, app, chunks[0]);

    // Bottom: FFT spectrum analyzer
    draw_fft_spectrum(f, app, chunks[1]);
}

fn draw_filter_controls(f: &mut Frame, app: &App, area: Rect) {
    // Split area into two panels - configuration and keyboard shortcuts
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(area);

    // Left panel - Current configuration
    let kalman_status = if app.signal_config.kalman_enabled {
        Span::styled("ON", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))
    } else {
        Span::styled("OFF", Style::default().fg(Color::Red))
    };

    let agc_status = if app.signal_config.agc_compensation {
        Span::styled("ON", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))
    } else {
        Span::styled("OFF", Style::default().fg(Color::Red))
    };

    let wiener_status = if app.signal_config.wiener_filter_enabled {
        Span::styled("ON", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))
    } else {
        Span::styled("OFF", Style::default().fg(Color::Red))
    };

    let controls_text = vec![
        Line::from(vec![Span::styled(
            "Current Filter Configuration",
            Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Kalman Filter:         "),
            kalman_status,
            Span::raw("  ["),
            Span::styled("K", Style::default().fg(Color::Cyan)),
            Span::raw("]"),
        ]),
        Line::from(vec![
            Span::raw("AGC Compensation:      "),
            agc_status,
            Span::raw("  ["),
            Span::styled("A", Style::default().fg(Color::Cyan)),
            Span::raw("]"),
        ]),
        Line::from(vec![
            Span::raw("Wiener Filter:         "),
            wiener_status,
            Span::raw("  ["),
            Span::styled("W", Style::default().fg(Color::Cyan)),
            Span::raw("]"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Butterworth Cutoff:    "),
            Span::styled(
                format!("{:.1} Hz", app.signal_config.butterworth_cutoff),
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            ),
            Span::raw("  ["),
            Span::styled("[ ]", Style::default().fg(Color::Cyan)),
            Span::raw("]"),
        ]),
        Line::from(vec![
            Span::raw("Noise Floor:           "),
            Span::styled(
                format!("{:.1} dBm", app.signal_config.noise_floor_dbm),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ),
            Span::raw("  ["),
            Span::styled("N M", Style::default().fg(Color::Cyan)),
            Span::raw("]"),
        ]),
    ];

    let controls = Paragraph::new(controls_text)
        .block(
            Block::default()
                .title("Filter Configuration")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Blue)),
        )
        .alignment(ratatui::layout::Alignment::Left);

    f.render_widget(controls, chunks[0]);

    // Right panel - Keyboard shortcuts
    let shortcuts_text = vec![
        Line::from(vec![Span::styled(
            "Keyboard Shortcuts",
            Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::styled("K", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::raw(" = Toggle Kalman"),
        ]),
        Line::from(vec![
            Span::styled("A", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::raw(" = Toggle AGC"),
        ]),
        Line::from(vec![
            Span::styled("W", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::raw(" = Toggle Wiener"),
        ]),
        Line::from(vec![
            Span::styled("[", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw(" = ↓ Cutoff Freq"),
        ]),
        Line::from(vec![
            Span::styled("]", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw(" = ↑ Cutoff Freq"),
        ]),
        Line::from(vec![
            Span::styled("N", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(" = ↑ Noise Floor"),
        ]),
        Line::from(vec![
            Span::styled("M", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(" = ↓ Noise Floor"),
        ]),
    ];

    let shortcuts = Paragraph::new(shortcuts_text)
        .block(
            Block::default()
                .title("Controls")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Magenta)),
        )
        .alignment(ratatui::layout::Alignment::Left);

    f.render_widget(shortcuts, chunks[1]);
}

fn draw_fft_spectrum(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();

    // Use real CSI amplitude data from the latest frame
    let fft_data: Vec<(f64, f64)> = if let Some(frame) = buffer.back() {
        // Apply filters based on configuration
        frame.subcarriers
            .iter()
            .enumerate()
            .map(|(i, sc)| {
                let mut amplitude = sc.amplitude as f64;

                // Apply Kalman filtering (simplified - just smoothing)
                if app.signal_config.kalman_enabled && i > 0 {
                    if let Some(prev_sc) = frame.subcarriers.get(i - 1) {
                        amplitude = amplitude * 0.7 + prev_sc.amplitude as f64 * 0.3;
                    }
                }

                // Apply AGC compensation (normalize)
                if app.signal_config.agc_compensation {
                    amplitude = amplitude.min(100.0);
                }

                // Apply noise floor threshold
                let noise_linear = 10_f64.powf((app.signal_config.noise_floor_dbm / 10.0) as f64);
                if amplitude < noise_linear {
                    amplitude = 0.0;
                }

                // Apply Wiener filter (simplified - noise reduction)
                if app.signal_config.wiener_filter_enabled {
                    amplitude = amplitude * 0.9;
                }

                // Apply Butterworth filter (simplified low-pass)
                let nyquist = 32.0; // Half of 64 subcarriers
                if i as f64 > (app.signal_config.butterworth_cutoff as f64) * 64.0 / (2.0 * nyquist) {
                    amplitude *= 0.1; // Attenuate high frequencies
                }

                (i as f64, amplitude)
            })
            .collect()
    } else {
        // No data yet - show flat line
        (0..64).map(|i| (i as f64, 0.0)).collect()
    };

    // Calculate max amplitude for dynamic scaling
    let max_amp = fft_data.iter().map(|(_, amp)| *amp).fold(0.0, f64::max);
    let y_bound = if max_amp > 0.0 { max_amp * 1.2 } else { 100.0 };

    let dataset = Dataset::default()
        .name("CSI Magnitude (Filtered)")
        .marker(symbols::Marker::Braille)
        .style(Style::default().fg(Color::Magenta))
        .graph_type(GraphType::Line)
        .data(&fft_data);

    let chart = Chart::new(vec![dataset])
        .block(
            Block::default()
                .title(format!(
                    "Real-time CSI Spectrum | Filters: K:{} A:{} W:{}",
                    if app.signal_config.kalman_enabled { "✓" } else { "✗" },
                    if app.signal_config.agc_compensation { "✓" } else { "✗" },
                    if app.signal_config.wiener_filter_enabled { "✓" } else { "✗" }
                ))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Magenta)),
        )
        .x_axis(
            Axis::default()
                .title("Subcarrier Index")
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, 64.0])
                .labels(vec![Span::from("0"), Span::from("16"), Span::from("32"), Span::from("48"), Span::from("64")]),
        )
        .y_axis(
            Axis::default()
                .title("Amplitude (Filtered)")
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, y_bound])
                .labels(vec![
                    Span::from("0"),
                    Span::from(format!("{:.0}", y_bound / 2.0)),
                    Span::from(format!("{:.0}", y_bound)),
                ]),
        );

    f.render_widget(chart, area);
}
