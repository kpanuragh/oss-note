mod action;
mod app;
mod block_text;
mod ui;

use std::io::{self, Stdout};

use anyhow::{Context, Result};
use crossterm::event::{self, Event};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use crate::action::map_key;
use crate::app::AppState;
use note_core::Workspace;

/// Restores the terminal on drop, even if the app panics.
struct TermGuard;
impl Drop for TermGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
    }
}

fn main() -> Result<()> {
    let path = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let ws = Workspace::open(&path).context("failed to open workspace")?;
    let mut app = AppState::new(ws).context("failed to load workspace")?;

    enable_raw_mode().context("enable raw mode")?;
    let _guard = TermGuard;
    execute!(io::stdout(), EnterAlternateScreen).context("enter alternate screen")?;
    let mut term = Terminal::new(CrosstermBackend::new(io::stdout())).context("init terminal")?;

    run(&mut term, &mut app)?;

    // Save on exit if there are unsaved edits.
    if let Some(o) = app.open.as_ref() {
        if o.dirty {
            let _ = app.ws.save_page(&o.rel_path, &o.page);
        }
    }
    Ok(())
}

fn run(term: &mut Terminal<CrosstermBackend<Stdout>>, app: &mut AppState) -> Result<()> {
    loop {
        term.draw(|f| ui::render(f, app))?;
        if let Event::Key(key) = event::read()? {
            if key.kind == event::KeyEventKind::Press {
                if let Some(action) = map_key(app.mode, app.focus, key) {
                    app.apply(action);
                }
            }
        }
        if app.should_quit {
            break;
        }
    }
    Ok(())
}
