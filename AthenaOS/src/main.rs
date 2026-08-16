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
    size: u64,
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
        Some("pdf" | "md" | "txt" | "docx")
    )
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    books: Vec<Book>,
) -> io::Result<()> {
    let mut selected = 0;

    loop {
        terminal.draw(|frame| {

            let area = frame.area();

            let layout = ratatui::layout::Layout::default()
                .direction(ratatui::layout::Direction::Horizontal)
                .constraints([
                    ratatui::layout::Constraint::Percentage(30),
                    ratatui::layout::Constraint::Percentage(70),
                ])
                .split(area);

            let items: Vec<ListItem> = books
                .iter()
                .map(|book| {
                    ListItem::new(format!("📚 {}", book.name))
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

            if !books.is_empty() {
                state.select(Some(selected));
            }

            frame.render_stateful_widget(
                list,
                layout[0],
                &mut state,
            );

            let details = if let Some(book) = books.get(selected) {
                vec![
                    format!("Nombre: {}", book.name),
                    String::new(),
                    format!("Extensión: {}", file_type(&book.path)),
                    format!("Tamaño: {}", format_size(book.size)),
                    String::new(),
                    "Path:".to_string(),
                    book.path.display().to_string(),
                ]
            } else {
                vec!["Selecciona un libro para ver detalles.".to_string(),]
            };

            let details: Vec<ListItem> = details
                .into_iter()
                .map(ListItem::new)
                .collect();

            let details_list = List::new(details)
                .block(
                    Block::default()
                        .title(" Detalles ")
                        .borders(Borders::ALL),
                )
                .highlight_symbol("> ");

            frame.render_widget(details_list, layout[1]);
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

        let metadata = fs::metadata(&path)?;

        let name = entry
            .file_name()
            .to_string_lossy()
            .to_string();

        books.push(Book { name, path, size: metadata.len(), });
    }

    books.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(books)
}

fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;

    let bytes = bytes as f64;

    if bytes >= GB {
        format!("{:.1} GB", bytes / GB)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes / MB)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes / KB)
    } else {
        format!("{} B", bytes as u64)
    }
}

fn file_type(path: &Path) -> String {
    path.extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("unknown")
        .to_uppercase()
}