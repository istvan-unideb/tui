use crate::state::AppState;
use crate::components::utils::create_gradient_text;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppState) {
    let mut event_lines = vec![];
    for e in state.recent_events.iter().rev() {
        event_lines.push(create_gradient_text(e.as_str()));
    }

    let events_paragraph = Paragraph::new(event_lines)
        .block(Block::default().title(create_gradient_text(" Rendszerfolyamatok és Redis Események (Pub/Sub) ")).borders(Borders::ALL).border_style(Style::default().fg(Color::Rgb(0, 255, 255))))
        .style(Style::default().fg(Color::White))
        .wrap(Wrap { trim: true });
    f.render_widget(events_paragraph, area);
}