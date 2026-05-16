use crate::state::AppState;
use crate::components::utils::create_gradient_text;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppState) {
    let battery_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    // Akkumulátor Diagram
    let active_color = match state.battery_pct {
        0..=20 => Color::Red,
        21..=50 => Color::Yellow,
        _ => Color::Rgb(0, 255, 255),
    };

    let bar_width = 14;
    let filled_chars = (state.battery_pct as usize * bar_width) / 100;
    let empty_chars = bar_width.saturating_sub(filled_chars);

    let bar_filled = Span::styled("█".repeat(filled_chars), Style::default().fg(active_color));
    let bar_empty = Span::styled("░".repeat(empty_chars), Style::default().fg(Color::DarkGray));

    let battery_lines = vec![
        Line::from(""), // Üres sor a függőleges középre igazításhoz
        Line::from(vec![
            Span::styled("      ╭", Style::default().fg(Color::White)),
            Span::styled("─".repeat(bar_width), Style::default().fg(Color::White)),
            Span::styled("╮", Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled(" BAT  │", Style::default().fg(Color::Rgb(0, 255, 255)).add_modifier(Modifier::BOLD)),
            bar_filled,
            bar_empty,
            Span::styled("│▌   ", Style::default().fg(Color::White)),
            Span::styled(format!("{:>3}%", state.battery_pct), Style::default().fg(active_color).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("      ╰", Style::default().fg(Color::White)),
            Span::styled("─".repeat(bar_width), Style::default().fg(Color::White)),
            Span::styled("╯    ", Style::default().fg(Color::White)),
            Span::styled(format!("{:.2} V", state.voltage), Style::default().fg(Color::DarkGray)),
        ]),
    ];
    let battery_paragraph = Paragraph::new(battery_lines)
        .block(Block::default().title(create_gradient_text(" Akkumulátor ")).borders(Borders::ALL).border_style(Style::default().fg(Color::Rgb(0, 255, 255))));
    f.render_widget(battery_paragraph, battery_chunks[0]);

    // Szünetmentes (UPS) Diagram
    let ups_color = match state.ups_capacity {
        0..=20 => Color::Red,
        21..=50 => Color::Yellow,
        _ => Color::Rgb(0, 255, 255),
    };

    let ups_filled_chars = (state.ups_capacity as usize * bar_width) / 100;
    let ups_empty_chars = bar_width.saturating_sub(ups_filled_chars);

    let ups_bar_filled = Span::styled("█".repeat(ups_filled_chars), Style::default().fg(ups_color));
    let ups_bar_empty = Span::styled("░".repeat(ups_empty_chars), Style::default().fg(Color::DarkGray));

    let ups_lines = vec![
        Line::from(""), // Üres sor a függőleges középre igazításhoz
        Line::from(vec![
            Span::styled("      ╭", Style::default().fg(Color::White)),
            Span::styled("─".repeat(bar_width), Style::default().fg(Color::White)),
            Span::styled("╮", Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled(" UPS  │", Style::default().fg(Color::Rgb(0, 255, 255)).add_modifier(Modifier::BOLD)),
            ups_bar_filled,
            ups_bar_empty,
            Span::styled("│▌   ", Style::default().fg(Color::White)),
            Span::styled(format!("{:>3}%", state.ups_capacity), Style::default().fg(ups_color).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("      ╰", Style::default().fg(Color::White)),
            Span::styled("─".repeat(bar_width), Style::default().fg(Color::White)),
            Span::styled("╯    ", Style::default().fg(Color::White)),
            Span::styled(format!("{:.2} V", state.ups_voltage), Style::default().fg(Color::DarkGray)),
        ]),
    ];
    let ups_paragraph = Paragraph::new(ups_lines)
        .block(Block::default().title(create_gradient_text(" Szünetmentes (UPS) ")).borders(Borders::ALL).border_style(Style::default().fg(Color::Rgb(0, 255, 255))));
    f.render_widget(ups_paragraph, battery_chunks[1]);
}