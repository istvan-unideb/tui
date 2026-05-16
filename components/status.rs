use crate::state::AppState;
use crate::components::utils::create_gradient_text;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppState) {
    let status_text = vec![
        create_gradient_text(&format!("Aktiválva:                {}", if state.is_commissioned { "IGEN" } else { "NEM" })),
        if state.alarm_active {
            Line::from(vec![
                Span::styled("Riasztás:                 ", Style::default().fg(Color::Rgb(0, 255, 255))),
                Span::styled("AKTÍV!", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD).add_modifier(Modifier::SLOW_BLINK)),
            ])
        } else {
            create_gradient_text("Riasztás:                 Nyugalom")
        },
        create_gradient_text(&format!("Szerviz Mód:              {}", if state.service_mode { "BEKAPCSOLVA" } else { "Kikapcsolva" })),
        create_gradient_text(&format!("Tápellátás:               {}", state.power_source.to_uppercase())),
        create_gradient_text(&format!("Utolsó forgatás:          {}", state.last_rotation_time)),
    ];

    let status_block = Paragraph::new(status_text)
        .block(Block::default().title(create_gradient_text(" Szenzor és Állapot Adatok ")).borders(Borders::ALL).border_style(Style::default().fg(Color::Rgb(0, 255, 255))));
    f.render_widget(status_block, area);
}