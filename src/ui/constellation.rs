use ringbuffer::RingBuffer;
use ratatui::{
    backend::Backend,
    layout::Rect,
    style::{Color, Style},
    symbols,
    text::{Line, Span},
    widgets::{Axis, Block, Borders, Chart, Dataset, GraphType, Paragraph},
    Frame,
};

use crate::app::App;

/// Tab 2: Constellation Diagram (IQ Plot)
pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();

    let iq_data: Vec<(f64, f64)> = if let Some(frame) = (*buffer).back() {
        frame
            .subcarriers
            .iter()
            .map(|sc| {
                let (real, imag) = (sc.complex.re as f64, sc.complex.im as f64);
                (real, imag)
            })
            .collect()
    } else {
        vec![]
    };

    let mut datasets = vec![];
    if !iq_data.is_empty() {
        datasets.push(
            Dataset::default()
                .name("Subcarriers")
                .marker(symbols::Marker::Dot)
                .style(Style::default().fg(Color::Cyan))
                .graph_type(GraphType::Scatter)
                .data(&iq_data),
        );
    }

    // Calculate SNR and EVM
    let snr = calculate_snr(&buffer);
    let evm = calculate_evm(&buffer);

    let chart = Chart::new(datasets)
        .block(
            Block::default()
                .title(format!(
                    "Constellation Diagram | SNR: {:.1} dB | EVM: {:.2}%",
                    snr, evm
                ))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Green)),
        )
        .x_axis(
            Axis::default()
                .title("In-Phase (I)")
                .style(Style::default().fg(Color::Gray))
                .bounds([-100.0, 100.0])
                .labels(vec![Span::from("-100"), Span::from("0"), Span::from("100")]),
        )
        .y_axis(
            Axis::default()
                .title("Quadrature (Q)")
                .style(Style::default().fg(Color::Gray))
                .bounds([-100.0, 100.0])
                .labels(vec![Span::from("-100"), Span::from("0"), Span::from("100")]),
        );

    f.render_widget(chart, area);
}

fn calculate_snr(buffer: &ringbuffer::AllocRingBuffer<crate::types::CSIFrame>) -> f32 {
    // Simplified SNR calculation
    if buffer.is_empty() {
        return 0.0;
    }

    let avg_power: f32 = buffer
        .iter()
        .flat_map(|frame| frame.subcarriers.iter())
        .map(|sc| sc.amplitude.powi(2))
        .sum::<f32>()
        / (*buffer).len() as f32;

    10.0 * avg_power.log10()
}

fn calculate_evm(buffer: &ringbuffer::AllocRingBuffer<crate::types::CSIFrame>) -> f32 {
    // Simplified EVM calculation (Error Vector Magnitude)
    5.5 // Placeholder
}
