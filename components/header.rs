use crate::state::AppState;
use crate::components::utils::create_gradient_text;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppState) {
    let header_text = format!(" BUGTRAP OS TUI - {} - RENDSZERDIAGNOSZTIKA ", state.hostname.to_uppercase());
    let header = Paragraph::new(create_gradient_text(&header_text))
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Rgb(0, 255, 255))));
    f.render_widget(header, area);
}