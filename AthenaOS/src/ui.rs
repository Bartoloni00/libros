use std::io;
use std::path::PathBuf;

use crossterm::event::{self, Event, KeyCode};

use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Terminal,
};

use crate::book::Book;
use crate::document::extract_and_save;
use crate::utils::{file_type, format_size};

struct ReaderState {
    path: Option<PathBuf>,
    content: String,
    scroll: usize,
}

enum AppView {
    Books,
    Reader,
    /*Courses,
    Quiz,*/
}

struct App {
    view: AppView,
    books: Vec<Book>,
    selected_book: usize,
    reader: ReaderState,
    status_message: String,
}

pub fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    books: Vec<Book>,
) -> io::Result<()> {
    let mut app = App {
        view: AppView::Books,
        books,
        selected_book: 0,
        reader: ReaderState {
            path: None,
            content: String::new(),
            scroll: 0,
        },
        status_message: String::new(),
    };

    loop {
        terminal.draw(|frame| {
            match app.view {
                AppView::Books => {
                    draw_books(frame, &app);
                }

                AppView::Reader => {
                    draw_reader(frame, &app);
                }

                /*pView::Courses => {
                    // Próximamente
                }

                AppView::Quiz => {
                    // Próximamente
                }*/
            }
        })?;

        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match app.view {
                    AppView::Books => {
                        if handle_books_input(&mut app, key.code) {
                            return Ok(());
                        }
                    }

                    AppView::Reader => {
                        handle_reader_input(&mut app, key.code);
                    }

                   /*ppView::Courses => {}

                    AppView::Quiz => {}*/
                }
            }
        }
    }
}

fn draw_books(
    frame: &mut ratatui::Frame,
    app: &App,
) {
    let area = frame.area();

    let layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(30),
            Constraint::Percentage(70),
        ])
        .split(area);

    let items: Vec<ListItem> = app
        .books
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

    if !app.books.is_empty() {
        state.select(Some(app.selected_book));
    }

    frame.render_stateful_widget(
        list,
        layout[0],
        &mut state,
    );

    let details = if let Some(book) = app.books.get(app.selected_book) {
        vec![
            format!("Nombre: {}", book.name),
            String::new(),
            format!("Extensión: {}", file_type(&book.path)),
            format!("Tamaño: {}", format_size(book.size)),
            String::new(),
            "Path:".to_string(),
            book.path.display().to_string(),
            String::new(),
            "Comandos:".to_string(),
            "Enter → Abrir documento".to_string(),
            "e → Extraer documento".to_string(),
            "q → Salir".to_string(),
            String::new(),
            app.status_message.clone(),
        ]
    } else {
        vec![
            "Selecciona un libro para ver detalles.".to_string()
        ]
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
        );

    frame.render_widget(details_list, layout[1]);
}

fn draw_reader(
    frame: &mut ratatui::Frame,
    app: &App,
) {
    let area = frame.area();

    let title = app
        .reader
        .path
        .as_ref()
        .and_then(|path| path.file_name())
        .and_then(|name| name.to_str())
        .unwrap_or("Documento");

    let paragraph = Paragraph::new(app.reader.content.as_str())
        .block(
            Block::default()
                .title(format!(" {} ", title))
                .borders(Borders::ALL),
        )
        .wrap(Wrap { trim: false })
        .scroll((app.reader.scroll as u16, 0));

    frame.render_widget(paragraph, area);
}

fn handle_books_input(
    app: &mut App,
    key: KeyCode,
) -> bool {
    match key {
        KeyCode::Char('q') => true,

        KeyCode::Down => {
            if app.selected_book + 1 < app.books.len() {
                app.selected_book += 1;
            }

            false
        }

        KeyCode::Up => {
            app.selected_book =
                app.selected_book.saturating_sub(1);

            false
        }

        KeyCode::Char('e') => {
            if let Some(book) = app.books.get(app.selected_book) {
                match extract_and_save(book) {
                    Ok(path) => {
                        app.status_message =
                            format!("✓ Guardado en {}", path.display());
                    }

                    Err(error) => {
                        app.status_message =
                            format!("✗ Error: {}", error);
                    }
                }
            }

            false
        }

        KeyCode::Enter => {
            open_selected_book(app);
            false
        }

        _ => false,
    }
}

fn handle_reader_input(
    app: &mut App,
    key: KeyCode,
) {
    match key {
        KeyCode::Esc => {
            app.view = AppView::Books;
        }

        KeyCode::Up => {
            app.reader.scroll =
                app.reader.scroll.saturating_sub(1);
        }

        KeyCode::Down => {
            app.reader.scroll =
                app.reader.scroll.saturating_add(1);
        }

        KeyCode::PageUp => {
            app.reader.scroll =
                app.reader.scroll.saturating_sub(10);
        }

        KeyCode::PageDown => {
            app.reader.scroll =
                app.reader.scroll.saturating_add(10);
        }

        _ => {}
    }
}

fn open_selected_book(app: &mut App) {
    let Some(book) = app.books.get(app.selected_book) else {
        return;
    };

    let documents_dir = PathBuf::from(
        std::env::var("HOME").unwrap()
    )
    .join("Documentos")
    .join("libros")
    .join(".athenaos")
    .join("documents");

    let Some(file_name) = book.path.file_stem() else {
        return;
    };

    let document_path = documents_dir.join(
        format!("{}.txt", file_name.to_string_lossy())
    );

    match std::fs::read_to_string(&document_path) {
        Ok(content) => {
            app.reader.path = Some(document_path);
            app.reader.content = content;
            app.reader.scroll = 0;
            app.view = AppView::Reader;
        }

        Err(_) => {
            app.status_message =
                "✗ Documento no generado. Presiona 'e' primero."
                    .to_string();
        }
    }
}