use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub enum ProcessError {
    DirectoryReadError(String),
}

impl fmt::Display for ProcessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProcessError::DirectoryReadError(msg) => write!(f, "Error reading directory: {}", msg),
        }
    }
}

impl Error for ProcessError {}
