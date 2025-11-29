use thiserror::Error;

use crate::storage::StorageError;
use crate::errors::ArgumentError;


#[derive(Error, Debug)]
pub enum CommandError {
    #[error("Invalid Command")]
    InvalidCommand,

    #[error("Invalid Command Argument")]
    InvalidArguments(#[from] ArgumentError),

    #[error("Storage Error: {0}")]
    Storage(#[from] StorageError)
}