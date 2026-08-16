use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Book {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
}
