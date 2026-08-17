mod book;
mod document;
mod scanner;
mod ui;
mod utils;

use std::io;

use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use scanner::{dirs_path, scan_books};
use ui::run_app;

fn main() -> io::Result<()> {
    let books_path = dirs_path();
    let books = scan_books(&books_path)?;

    enable_raw_mode()?;
    let mut stdout = io::stdout();

    execute!(stdout, EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    

    let result = run_app(&mut terminal, books);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}