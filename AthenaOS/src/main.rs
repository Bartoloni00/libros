mod book;
mod document;
mod scanner;
mod ui;
mod utils;

use std::io;
use document::parse;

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

    let book = books
        .iter()
        .find(|book| book.name.contains("Clean Code ( PDFDrive.com ).pdf"))
        .expect("No encontramos Clean Architecture");

    let document = parse(book)
        .map_err(|error| io::Error::other(format!("{error:?}")))?;

    println!("Título: {}", document.title);
    println!("Caracteres: {}", document.text.len());
    println!("Primeros 500 caracteres:\n{}", &document.text[..document.text.len().min(500)]);   

    enable_raw_mode()?;
    let output = document::extract_and_save(book)
    .map_err(|error| io::Error::other(format!("{error:?}")))?;

println!("Documento guardado en: {}", output.display());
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