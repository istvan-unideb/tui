use crate::state::AppState;
use crate::components::{events, header, power, sensors, status, system};
use ratatui::{layout::{Constraint, Direction, Layout}, Frame};

/// A TUI globális rajzoló funkciója, amely meghívja a részegységeket
pub fn draw(f: &mut Frame, state: &AppState) {
    // Képernyő fő felosztása
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Length(15), Constraint::Min(3)])
        .split(f.size());

    header::draw(f, chunks[0], state);

    // Középső szekció felosztása (Bal és Jobb)
    let middle_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[1]);

    let left_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(7), Constraint::Min(8)])
        .split(middle_chunks[0]);

    status::draw(f, left_chunks[0], state);
    power::draw(f, left_chunks[1], state);

    let right_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Length(6), Constraint::Length(6)])
        .split(middle_chunks[1]);

    system::draw(f, right_chunks[0], state);
    sensors::draw_row1(f, right_chunks[1], state);
    sensors::draw_row2(f, right_chunks[2], state);

    events::draw(f, chunks[2], state);
}