use thiserror::Error;

#[derive(Error, Debug)]
pub enum DslError {
    #[error("An unknown DSL error occurred")]
    Unknown,
    // Add specific DSL errors here later
} 