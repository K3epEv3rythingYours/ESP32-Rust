use ratatui::{
    layout::{Constraint, Direction, Layout, Rect, Alignment},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, List, ListItem, Gauge, Chart, Dataset, GraphType, Sparkline},
    Frame, symbols,
};
use ringbuffer::RingBuffer;
use std::collections::VecDeque;

use crate::app::App;

/// Tab 9: Room Vision - Real CSI-based occupancy detection and visualization
pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(70), Constraint::Percentage(30)])
        .split(area);

    let view_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(main_chunks[0]);

    // Right panel: Real occupancy statistics
    draw_occupancy_statistics(f, app, main_chunks[1]);

    // Top-left: CSI heatmap visualization
    draw_csi_heatmap(f, app, view_chunks[0]);

    // Bottom-left: Motion tracking graph
    draw_motion_tracking(f, app, view_chunks[1]);
}

fn draw_csi_heatmap(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();

    // Create a heatmap visualization from CSI amplitudes
    let mut heatmap_lines = vec![
        Line::from(vec![Span::styled(
            "CSI-Based Spatial Occupancy Map",
            Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow),
        )]),
        Line::from(""),
    ];

    if buffer.len() >= 10 {
        // Get recent frames for spatial analysis
        let recent_frames: Vec<_> = buffer.iter().rev().take(10).collect();

        // Divide subcarriers into spatial zones (simulating different room areas)
        let zones = 8; // 8 spatial zones across the room
        let subcarriers_per_zone = 64 / zones;

        for zone_idx in 0..zones {
            let start_sc = zone_idx * subcarriers_per_zone;
            let end_sc = start_sc + subcarriers_per_zone;

            // Calculate average amplitude for this zone
            let mut zone_amplitude = 0.0;
            let mut zone_variance = 0.0;
            let mut sample_count = 0;

            for frame in &recent_frames {
                for i in start_sc..end_sc {
                    if let Some(sc) = frame.subcarriers.get(i) {
                        zone_amplitude += sc.amplitude;
                        sample_count += 1;
                    }
                }
            }

            if sample_count > 0 {
                zone_amplitude /= sample_count as f32;

                // Calculate variance for motion detection
                for frame in &recent_frames {
                    for i in start_sc..end_sc {
                        if let Some(sc) = frame.subcarriers.get(i) {
                            let diff = sc.amplitude - zone_amplitude;
                            zone_variance += diff * diff;
                        }
                    }
                }
                zone_variance /= sample_count as f32;
            }

            // Create visual representation based on activity level
            let activity_char = if zone_variance > 20.0 {
                "█" // High activity
            } else if zone_variance > 10.0 {
                "▓" // Medium activity
            } else if zone_variance > 5.0 {
                "▒" // Low activity
            } else {
                "░" // No activity
            };

            let activity_color = if zone_variance > 20.0 {
                Color::Red
            } else if zone_variance > 10.0 {
                Color::Yellow
            } else if zone_variance > 5.0 {
                Color::Green
            } else {
                Color::DarkGray
            };

            // Build visualization row
            let mut row_spans = vec![
                Span::raw(format!("Zone {}: ", zone_idx + 1)),
            ];

            for _ in 0..10 {
                row_spans.push(Span::styled(activity_char, Style::default().fg(activity_color)));
                row_spans.push(Span::raw(" "));
            }

            row_spans.push(Span::raw(format!(" [{:.1}]", zone_variance)));

            heatmap_lines.push(Line::from(row_spans));
        }
    } else {
        heatmap_lines.push(Line::from("Waiting for CSI data..."));
    }

    heatmap_lines.push(Line::from(""));
    heatmap_lines.push(Line::from(vec![
        Span::raw("Legend: "),
        Span::styled("█", Style::default().fg(Color::Red)),
        Span::raw(" High "),
        Span::styled("▓", Style::default().fg(Color::Yellow)),
        Span::raw(" Medium "),
        Span::styled("▒", Style::default().fg(Color::Green)),
        Span::raw(" Low "),
        Span::styled("░", Style::default().fg(Color::DarkGray)),
        Span::raw(" None"),
    ]));

    let heatmap_widget = Paragraph::new(heatmap_lines)
        .block(
            Block::default()
                .title("Real-time Spatial Activity Map")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .alignment(Alignment::Left);

    f.render_widget(heatmap_widget, area);
}

fn draw_motion_tracking(f: &mut Frame, app: &App, area: Rect) {
    let buffer = app.csi_buffer.lock().unwrap();

    // Create motion intensity graph over time
    let motion_data: Vec<(f64, f64)> = if buffer.len() >= 50 {
        buffer.iter()
            .rev()
            .take(50)
            .enumerate()
            .map(|(i, frame)| {
                // Calculate motion intensity from CSI amplitude variance
                let mut variance = 0.0;
                let mean = frame.subcarriers.iter().map(|sc| sc.amplitude).sum::<f32>() / 64.0;

                for sc in &frame.subcarriers {
                    let diff = sc.amplitude - mean;
                    variance += diff * diff;
                }
                variance /= 64.0;

                (i as f64, variance as f64)
            })
            .collect()
    } else {
        vec![(0.0, 0.0)]
    };

    // Determine occupancy thresholds
    let one_person_threshold = vec![(0.0, 5.0), (50.0, 5.0)];
    let multi_person_threshold = vec![(0.0, 15.0), (50.0, 15.0)];

    let datasets = vec![
        Dataset::default()
            .name("Motion Intensity")
            .marker(symbols::Marker::Braille)
            .style(Style::default().fg(Color::Cyan))
            .graph_type(GraphType::Line)
            .data(&motion_data),
        // Occupancy threshold lines
        Dataset::default()
            .name("1 Person Threshold")
            .marker(symbols::Marker::HalfBlock)
            .style(Style::default().fg(Color::Green))
            .graph_type(GraphType::Line)
            .data(&one_person_threshold),
        Dataset::default()
            .name("2+ People Threshold")
            .marker(symbols::Marker::HalfBlock)
            .style(Style::default().fg(Color::Yellow))
            .graph_type(GraphType::Line)
            .data(&multi_person_threshold),
    ];

    let chart = Chart::new(datasets)
        .block(
            Block::default()
                .title("Motion Tracking & Occupancy Detection")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .x_axis(
            ratatui::widgets::Axis::default()
                .title("Time (frames ago)")
                .bounds([0.0, 50.0])
                .labels(vec![Span::from("Now"), Span::from("25"), Span::from("50")])
        )
        .y_axis(
            ratatui::widgets::Axis::default()
                .title("Motion Intensity")
                .bounds([0.0, 50.0])
                .labels(vec![Span::from("0"), Span::from("25"), Span::from("50")])
        );

    f.render_widget(chart, area);
}

fn draw_occupancy_statistics(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(10),  // Current occupancy
            Constraint::Length(6),   // Confidence gauge
            Constraint::Length(8),   // Motion sparkline
            Constraint::Min(0),      // Activity log
        ])
        .split(area);

    let buffer = app.csi_buffer.lock().unwrap();

    // Calculate real occupancy from CSI variance patterns
    let mut estimated_occupancy = 0;
    let mut confidence = 0.0;
    let mut activity_type = "No Activity";
    let mut motion_level = 0.0;

    if buffer.len() >= 20 {
        // Analyze last 20 frames for occupancy
        let frames: Vec<_> = buffer.iter().rev().take(20).collect();

        // Calculate overall variance pattern
        let mut total_variance = 0.0;
        let mut mean_amplitude = 0.0;
        let mut peak_variance: f32 = 0.0;
        let mut sample_count = 0;

        for frame in &frames {
            for sc in &frame.subcarriers {
                mean_amplitude += sc.amplitude;
                sample_count += 1;
            }
        }
        mean_amplitude /= sample_count as f32;

        for frame in &frames {
            let mut frame_variance = 0.0;
            for sc in &frame.subcarriers {
                let diff = sc.amplitude - mean_amplitude;
                frame_variance += diff * diff;
            }
            frame_variance /= 64.0;
            total_variance += frame_variance;
            peak_variance = peak_variance.max(frame_variance);
        }
        total_variance /= frames.len() as f32;

        // Estimate occupancy based on variance patterns
        // These thresholds should be calibrated for your specific environment
        if total_variance < 2.0 {
            estimated_occupancy = 0;
            activity_type = "Empty Room";
            confidence = 90.0;
        } else if total_variance < 8.0 {
            estimated_occupancy = 1;
            activity_type = if peak_variance > 10.0 { "Person Moving" } else { "Person Still" };
            confidence = 75.0 + (5.0 - (total_variance - 2.0).abs()) * 5.0;
        } else if total_variance < 20.0 {
            estimated_occupancy = 2;
            activity_type = "Multiple People";
            confidence = 60.0 + (10.0 - (total_variance - 8.0).abs()) * 2.0;
        } else {
            estimated_occupancy = 3;
            activity_type = "High Activity";
            confidence = 50.0;
        }

        motion_level = total_variance;
    }

    // Current occupancy display
    let occupancy_color = match estimated_occupancy {
        0 => Color::Gray,
        1 => Color::Green,
        2 => Color::Yellow,
        _ => Color::Red,
    };

    let occupancy_text = vec![
        Line::from(vec![
            Span::styled("Real Occupancy Detection", Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("People: "),
            Span::styled(
                format!("{}", estimated_occupancy),
                Style::default().fg(occupancy_color).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::raw("Activity: "),
            Span::styled(activity_type, Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::raw("Motion: "),
            Span::styled(
                format!("{:.1}", motion_level),
                Style::default().fg(if motion_level > 10.0 { Color::Red } else { Color::Green }),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Based on: "),
            Span::styled("CSI Variance", Style::default().fg(Color::Gray)),
        ]),
    ];

    let occupancy_widget = Paragraph::new(occupancy_text)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)));

    f.render_widget(occupancy_widget, chunks[0]);

    // Confidence gauge
    let confidence_gauge = Gauge::default()
        .block(Block::default()
            .title("Detection Confidence")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)))
        .gauge_style(Style::default().fg(
            if confidence > 70.0 { Color::Green }
            else if confidence > 50.0 { Color::Yellow }
            else { Color::Red }
        ))
        .ratio((confidence / 100.0) as f64)
        .label(format!("{:.0}%", confidence));

    f.render_widget(confidence_gauge, chunks[1]);

    // Motion history sparkline
    let motion_history: Vec<u64> = if buffer.len() >= 20 {
        buffer.iter()
            .rev()
            .take(20)
            .map(|frame| {
                let variance = frame.subcarriers.iter()
                    .map(|sc| sc.amplitude as f64)
                    .fold(0.0, |acc, amp| acc + amp) / 64.0;
                (variance * 10.0) as u64
            })
            .collect()
    } else {
        vec![0; 20]
    };

    let sparkline = Sparkline::default()
        .block(Block::default()
            .title("Motion History (20 frames)")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)))
        .data(&motion_history)
        .style(Style::default().fg(Color::Yellow));

    f.render_widget(sparkline, chunks[2]);

    // Activity log
    let mut activity_log = vec![
        ListItem::new(Line::from(vec![
            Span::styled("Activity Log:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ])),
        ListItem::new(Line::from("")),
    ];

    // Generate activity events based on variance changes
    if buffer.len() >= 30 {
        let mut prev_occupancy = 0;
        for i in (0..buffer.len().min(100)).step_by(10) {
            if let Some(frame) = buffer.iter().nth(i) {
                let variance = frame.subcarriers.iter()
                    .map(|sc| sc.amplitude)
                    .fold(0.0, |acc, amp| acc + amp) / 64.0;

                let curr_occupancy = if variance < 2.0 { 0 }
                    else if variance < 8.0 { 1 }
                    else { 2 };

                if curr_occupancy != prev_occupancy {
                    let event = match (prev_occupancy, curr_occupancy) {
                        (0, 1) => "Person entered",
                        (1, 0) => "Person left",
                        (1, 2) => "More people entered",
                        (2, 1) => "People left",
                        _ => "Activity changed",
                    };

                    activity_log.push(ListItem::new(Line::from(vec![
                        Span::styled(format!("-{} ago: ", i), Style::default().fg(Color::Gray)),
                        Span::styled(event, Style::default().fg(Color::Green)),
                    ])));

                    prev_occupancy = curr_occupancy;
                }
            }
        }
    }

    if activity_log.len() == 2 {
        activity_log.push(ListItem::new(Line::from("No recent activity")));
    }

    let log_list = List::new(activity_log)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)));

    f.render_widget(log_list, chunks[3]);
}