// --- TUI Fő belépési pont ---
mod app;
mod components;
mod ui;
mod state;
mod sys_info;
mod tasks;

use app::App;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use redis::AsyncCommands;
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Terminál konfigurálása
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Redis kapcsolat létrehozása és TUI aktív állapot jelzése a Pythonnak
    let client = redis::Client::open("redis://127.0.0.1/")?;
    let mut con = client.get_multiplexed_async_connection().await?;
    // Beállítjuk a kulcsot, de adunk neki egy 5 másodperces élettartamot (TTL)
    let _: () = con.set_ex("state:tui_active", "true", 5).await?;

    // Alkalmazás állapotának és hálózati kapcsolatainak inicializálása
    let mut app = App::new().await?;
    
    // A fő eseményhurok futtatása
    let res = app.run(&mut terminal).await;

    // Szabályos kilépéskor azonnal töröljük a kulcsot (nem várjuk meg a lejáratot)
    let _: () = con.del("state:tui_active").await?;

    // Terminál visszaállítása eredeti állapotába
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("Hiba a TUI futtatása közben: {:?}", err)
    }

    Ok(())
}
