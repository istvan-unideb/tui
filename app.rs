use anyhow::Result;
use crossterm::event::{self, Event, KeyCode};
use redis::Client;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

use crate::state::AppState;
use crate::tasks::{spawn_event_subscriber, spawn_telemetry_poller};

pub struct App {
    pub state: Arc<Mutex<AppState>>,
    pub should_quit: bool,
}

impl App {
    pub async fn new() -> Result<Self> {
        // Új, tiszta állapot inicializálása a kiszervezett modulból
        let state = Arc::new(Mutex::new(AppState::new()));

        let client = Client::open("redis://127.0.0.1/")?;

        // 1. Feladat: Periodikus Polling elindítása a tasks modulból
        spawn_telemetry_poller(client.clone(), Arc::clone(&state));

        // 2. Feladat: Aszinkron Pub/Sub figyelő elindítása a tasks modulból
        spawn_event_subscriber(client.clone(), Arc::clone(&state));

        Ok(Self { state, should_quit: false })
    }

    pub async fn run<B: ratatui::backend::Backend>(&mut self, terminal: &mut ratatui::Terminal<B>) -> Result<()> {
        while !self.should_quit {
            let state = self.state.lock().await;
            terminal.draw(|f| crate::ui::draw(f, &state))?;
            drop(state);

            // Másodpercenként 10-szer ellenőrizzük a billentyűzetet
            if event::poll(Duration::from_millis(100))? {
                if let Event::Key(key) = event::read()? {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => self.should_quit = true,
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }
}