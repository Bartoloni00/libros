use std::{
    fs,
    io,
    path::{Path,PathBuf},
};

use crossterm::{
    event::{self,Event,KeyCode},
    execute,
    terminal::{disable_raw_mode,enable_raw_mode,EnterAlternateScreen,LeaveAlternateScreen,}
};

use ratatui::{
    backend::CrosstermBackend,
    widgets::{Block, Borders, List, ListItem, ListState},
    Terminal,
};

#[derive(Debug)]
struct Book {
    name: String,
    path: PathBuf,
}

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

fn dirs_path() -> PathBuf {
    PathBuf::from(
        std::env::var("HOME")
            .expect("No encontramos la variable de entorno HOME!"),
    )
    .join("Documentos")
    .join("libros")
    .join("libros")
}

fn is_supported_file(path: &Path) -> bool{
    matches!(
        path.extension()
            .and_then(|extension|extension.to_str())
            .map(|extension| extension.to_lowercase())
            .as_deref(),
        Some("pdf" | "md" | "txt" | "docs")
    )
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    books: Vec<Book>,
) -> io::Result<()> {
    let mut selected = 0;

    loop {
        terminal.draw(|frame| {
            let items: Vec<ListItem> = books
                .iter()
                .flat_map(|book| {
                    let mut items = vec![
                        ListItem::new(format!("📚 {}", book.name)),
                    ];

                    items
                })
                .collect();

            let list = List::new(items)
                .block(
                    Block::default()
                        .title(" AthenaOS ")
                        .borders(Borders::ALL),
                )
                .highlight_symbol("› ");

            let mut state = ListState::default();
            state.select(Some(selected));

            frame.render_stateful_widget(list, frame.area(), &mut state);
        })?;

        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => return Ok(()),

                    KeyCode::Down => {
                        selected += 1;
                    }

                    KeyCode::Up => {
                        selected = selected.saturating_sub(1);
                    }

                    _ => {}
                }
            }
        }
    }
}

fn scan_books(path: &Path) -> io::Result<Vec<Book>> {
    let mut books = Vec::new();

    if !path.exists() {
        return Ok(books);
    }

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        if !is_supported_file(&path) {
            continue;
        }

        let name = entry
            .file_name()
            .to_string_lossy()
            .to_string();

        books.push(Book { name, path });
    }

    books.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(books)
}