use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

/// Létrehoz egy balról-jobbra színátmenetes szöveget (Ciánból sötétkékbe).
pub fn create_gradient_text(text: &str) -> Line<'static> {
    let mut spans = Vec::new();
    let len = text.chars().count().max(1) as f32;
    for (i, c) in text.chars().enumerate() {
        let ratio = i as f32 / len;
        let r = (ratio * 255.0) as u8;
        let g = ((1.0 - ratio) * 255.0) as u8;
        let b = 255;
        spans.push(Span::styled(
            c.to_string(),
            Style::default().fg(Color::Rgb(r, g, b)).add_modifier(Modifier::BOLD),
        ));
    }
    Line::from(spans)
}