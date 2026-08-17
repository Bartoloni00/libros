use std::io;
use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    backend::CrosstermBackend,
    widgets::{Block, Borders, List, ListItem, ListState},
    Terminal,
};
use crate::book::Book;
use crate::utils::{file_type, format_size};
use crate::document::extract_and_save;

pub fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    books: Vec<Book>,
) -> io::Result<()> {
    let mut selected = 0;
    let mut status_message = String::new();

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
                    String::new(),
                    "Comandos:".to_string(),
                    "e → Extraer documento".to_string(),
                    "q → Salir".to_string(),
                    String::new(),
                    status_message.clone(),
                ]
            } else {
                vec!["Selecciona un libro para ver detalles.".to_string()]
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
                    KeyCode::Char('e') => {
                        if let Some(book) = books.get(selected) {
                            match extract_and_save(book) {
                                Ok(path) => {
                                    status_message =
                                        format!("✓ Guardado en {}", path.display());
                                }
                                Err(error) => {
                                    status_message =
                                        format!("✗ Error: {:?}", error);
                                }
                            }
                        }
                    }
                    KeyCode::Down => {
                        if selected + 1 < books.len() {
                            selected += 1;
                        }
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
