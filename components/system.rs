use crate::state::AppState;
use crate::components::utils::create_gradient_text;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Gauge},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppState) {
    let cpu_ram_disk_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33), 
            Constraint::Percentage(34), 
            Constraint::Percentage(33)
        ])
        .split(area);

    // CPU Hőmérséklet Gauge
    let cpu_gauge = Gauge::default()
        .block(Block::default().title(create_gradient_text(&format!(" CPU Hőmérséklet: {:.1} °C ", state.cpu_temp))).borders(Borders::ALL).border_style(Style::default().fg(Color::Rgb(0, 255, 255))))
        .gauge_style(Style::default().fg(Color::Rgb(0, 255, 200)).bg(Color::DarkGray))
        .percent((state.cpu_temp as u16).clamp(0, 100));
    f.render_widget(cpu_gauge, cpu_ram_disk_chunks[0]);

    // RAM Használat Gauge
    let ram_gauge = Gauge::default()
        .block(Block::default().title(create_gradient_text(&format!(" RAM Használat: {:.1} GB ", state.ram_used))).borders(Borders::ALL).border_style(Style::default().fg(Color::Rgb(0, 255, 255))))
        .gauge_style(Style::default().fg(Color::Rgb(50, 200, 255)).bg(Color::DarkGray))
        .percent((state.ram_usage as u16).clamp(0, 100))
        .label(format!("Elérhető: {:.1} GB", state.ram_free));
    f.render_widget(ram_gauge, cpu_ram_disk_chunks[1]);

    // Tárhely (SD Kártya) Használat Gauge
    let disk_gauge = Gauge::default()
        .block(Block::default().title(create_gradient_text(&format!(" Tárhely: {:.1} GB ", state.disk_used))).borders(Borders::ALL).border_style(Style::default().fg(Color::Rgb(0, 255, 255))))
        .gauge_style(Style::default().fg(Color::LightMagenta).bg(Color::DarkGray))
        .percent((state.disk_usage as u16).clamp(0, 100))
        .label(format!("Összesen: {:.1} GB", state.disk_total));
    f.render_widget(disk_gauge, cpu_ram_disk_chunks[2]);
}