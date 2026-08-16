use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use crate::book::Book;

pub fn dirs_path() -> PathBuf {
    PathBuf::from(
        std::env::var("HOME")
            .expect("No encontramos la variable de entorno HOME!"),
    )
    .join("Documentos")
    .join("libros")
    .join("libros")
}

pub fn is_supported_file(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|extension| extension.to_str())
            .map(|extension| extension.to_lowercase())
            .as_deref(),
        Some("pdf" | "md" | "txt" | "docx")
    )
}

pub fn scan_books(path: &Path) -> io::Result<Vec<Book>> {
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

        books.push(Book {
            name,
            path,
            size: metadata.len(),
        });
    }

    books.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(books)
}
