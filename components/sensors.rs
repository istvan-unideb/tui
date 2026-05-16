use crate::state::AppState;
use crate::components::utils::create_gradient_text;
use std::time::{SystemTime, UNIX_EPOCH};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw_row1(f: &mut Frame, area: Rect, state: &AppState) {
    let grid_row1 = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let time_ms = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();

    // --- MOBIL TÉRERŐ (RSSI) ---
    let (bars_count, status_text, status_color) = match state.rssi {
        -65.. => (5, "Kiváló", Color::Green),
        -75..=-66 => (4, "Jó", Color::Cyan),
        -85..=-76 => (3, "Közepes", Color::Yellow),
        -95..=-86 => (2, "Gyenge", Color::Rgb(255, 165, 0)),
        -105..=-96 => (1, "Nagyon gyenge", Color::Red),
        _ => (0, "Nincs jel", Color::DarkGray),
    };

    let rssi_art = match bars_count {
        5 => vec!["       █  ", "     ▆ █  ", "   ▄ ▆ █  "],
        4 => vec!["          ", "     ▆ █  ", "   ▄ ▆ █  "],
        3 => vec!["          ", "       █  ", "   ▄ ▆ █  "],
        2 => vec!["          ", "          ", "   ▄ ▆    "],
        1 => vec!["          ", "          ", "   ▄      "],
        _ => vec!["          ", "    X     ", "          "],
    };

    let rssi_bar = format!(" {:>3} dBm ", state.rssi);

    let rssi_lines = vec![
        Line::from(Span::styled(rssi_art[0], Style::default().fg(status_color))),
        Line::from(Span::styled(rssi_art[1], Style::default().fg(status_color))),
        Line::from(Span::styled(rssi_art[2], Style::default().fg(status_color))),
        Line::from(Span::styled(rssi_bar, Style::default().fg(status_color).add_modifier(Modifier::BOLD))),
    ];

    let rssi_block = Paragraph::new(rssi_lines)
        .alignment(ratatui::layout::Alignment::Center)
        .block(Block::default().title(create_gradient_text(&format!(" Mobil Térerő: {} ", status_text))).borders(Borders::ALL).border_style(Style::default().fg(Color::Rgb(0, 255, 255))));
    f.render_widget(rssi_block, grid_row1[0]);

    // --- DŐLÉS FIGYELŐ ---
    let tilt_color = if state.tilt > 15.0 { Color::Red } else if state.tilt > 5.0 { Color::Yellow } else { Color::Green };
    let tilt_art = if state.tilt > 15.0 {
        if (time_ms / 500) % 2 == 0 {
            vec![" ! DŐLÉS ! ", "   ╱ ⚬ ╱   ", "  ╰───╯    "]
        } else {
            vec!["    ╭───╮  ", "   ╱ ⚬ ╱   ", "  ╰───╯    "]
        }
    } else if state.tilt > 5.0 {
        vec!["    ╭───╮  ", "   ╱ ⚬ ╱   ", "  ╰───╯    "]
    } else {
        vec!["   ╭───╮   ", "   │ ⚬ │   ", "   ╰───╯   "]
    };

    let tilt_bar = format!(" {:>4.1}° fok ", state.tilt);

    let tilt_lines = vec![
        Line::from(Span::styled(tilt_art[0], Style::default().fg(tilt_color))),
        Line::from(Span::styled(tilt_art[1], Style::default().fg(tilt_color))),
        Line::from(Span::styled(tilt_art[2], Style::default().fg(tilt_color))),
        Line::from(Span::styled(tilt_bar, Style::default().fg(tilt_color).add_modifier(Modifier::BOLD))),
    ];

    let tilt_block = Paragraph::new(tilt_lines)
        .alignment(ratatui::layout::Alignment::Center)
        .block(Block::default().title(create_gradient_text(" Dőlés Figyelő ")).borders(Borders::ALL).border_style(Style::default().fg(Color::Rgb(0, 255, 255))));
    f.render_widget(tilt_block, grid_row1[1]);
}

pub fn draw_row2(f: &mut Frame, area: Rect, state: &AppState) {
    let grid_row2 = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let time_ms = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();

    // --- VENTILÁTOR ---
    let fan_color = if state.fan_pwm > 0 { Color::Rgb(0, 255, 200) } else { Color::DarkGray };
    let bar_width = 10;
    let fan_filled = (state.fan_pwm as usize * bar_width) / 100;
    let fan_empty = bar_width.saturating_sub(fan_filled);
    let fan_bar = format!(" [{}{}] {:>3}% ", "█".repeat(fan_filled), "░".repeat(fan_empty), state.fan_pwm);
    
    let fan_lines = vec![Line::from(""), Line::from(Span::styled(fan_bar, Style::default().fg(fan_color).add_modifier(Modifier::BOLD)))];
    let fan_block = Paragraph::new(fan_lines)
        .alignment(ratatui::layout::Alignment::Center)
        .block(Block::default().title(create_gradient_text(" Ventilátor ")).borders(Borders::ALL).border_style(Style::default().fg(Color::Rgb(0, 255, 255))));
    f.render_widget(fan_block, grid_row2[0]);

    // --- FÉNYFORRÁS ---
    let (light_color, light_bar);
    if state.service_mode {
        let is_pulse_on = (time_ms / 400) % 2 == 0;
        light_color = if is_pulse_on { Color::Magenta } else { Color::Rgb(139, 0, 139) };
        let service_text = "SZERVIZ MÓD";
        let padding_total = (bar_width + 7).saturating_sub(service_text.len());
        light_bar = format!("{}{}{}", " ".repeat(padding_total / 2), service_text, " ".repeat(padding_total - (padding_total / 2)));
    } else {
        light_color = if state.light_pwm > 0 { Color::Yellow } else { Color::DarkGray };
        let light_filled = (state.light_pwm as usize * bar_width) / 100;
        let light_empty = bar_width - light_filled;
        light_bar = format!(" [{}{}] {:>3}% ", "█".repeat(light_filled), "░".repeat(light_empty), state.light_pwm);
    }

    let light_lines = vec![Line::from(""), Line::from(Span::styled(light_bar, Style::default().fg(light_color).add_modifier(Modifier::BOLD)))];
    let light_block = Paragraph::new(light_lines)
        .alignment(ratatui::layout::Alignment::Center)
        .block(Block::default().title(create_gradient_text(" Fényforrás ")).borders(Borders::ALL).border_style(Style::default().fg(Color::Rgb(0, 255, 255))));
    f.render_widget(light_block, grid_row2[1]);
}