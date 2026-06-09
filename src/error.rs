use std::io;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ZkillCorpMonitorError {
    #[error("The requested item `{0}` was not found")]
    NotFound(String),

    #[error("Invalid configuration: {message}")]
    InvalidConfig { message: String, line: u32 },

    // The #[from] attribute automatically generates an `impl From<io::Error> for AppError`
    #[error("Disk I/O failure")]
    IoError(#[from] io::Error),
}
