use pdfsink_rs::PdfDocument;
use std::fs;
use std::path::PathBuf;
use crate::book::Book;

pub struct Document {
    pub title: String,
    pub pages: Option<u32>,
    pub markdown: String,
    pub text: String,
}

pub enum DocumentFormat {
    Pdf,
    Markdown,
    Text,
    Docx,
}

impl DocumentFormat {
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "pdf" => Some(Self::Pdf),
            "md" => Some(Self::Markdown),
            "txt" => Some(Self::Text),
            "docx" => Some(Self::Docx),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub enum DocumentError {
    UnsupportedFormat,
    FileNotFound,
    ParseError(String),
}

pub fn parse(book: &Book) -> Result<Document, DocumentError> {
    match book
        .path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.to_lowercase())
        .as_deref()
    {
        Some("pdf") => parse_pdf(book),
        Some("md") => parse_markdown(book),
        Some("txt") => parse_text(book),
        Some("docx") => parse_docx(book),
        _ => Err(DocumentError::UnsupportedFormat),
    }
}

fn parse_pdf(book: &Book) -> Result<Document, DocumentError> {
    if !book.path.exists() {
        return Err(DocumentError::FileNotFound);
    }

    let pdf = PdfDocument::open(&book.path)
        .map_err(|error| DocumentError::ParseError(error.to_string()))?;

    let words = pdf.extract_words();

    let text = words
        .iter()
        .map(|word| word.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");

    println!("Palabras extraídas: {}", words.len());
    println!("Caracteres extraídos: {}", text.len());

    Ok(Document {
        title: book.name.clone(),
        pages: None,
        markdown: text.clone(),
        text,
    })
}

pub fn extract_and_save(book: &Book) -> Result<PathBuf, DocumentError> {
    let document = parse(book)?;

    let documents_dir = PathBuf::from(
        std::env::var("HOME")
            .map_err(|_| DocumentError::FileNotFound)?
    )
    .join("Documentos")
    .join("libros")
    .join(".athenaos")
    .join("documents");

    fs::create_dir_all(&documents_dir)
        .map_err(|error| DocumentError::ParseError(error.to_string()))?;

    let file_name = book
    .path
    .file_stem()
    .unwrap()
    .to_string_lossy();

    let output_path =
        documents_dir.join(format!("{file_name}.txt"));

    fs::write(&output_path, document.text)
        .map_err(|error| DocumentError::ParseError(error.to_string()))?;

    Ok(output_path)
}

fn parse_markdown(_book: &Book) -> Result<Document, DocumentError> {
    todo!()
}

fn parse_text(_book: &Book) -> Result<Document, DocumentError> {
    todo!()
}

fn parse_docx(_book: &Book) -> Result<Document, DocumentError> {
    todo!()
}
