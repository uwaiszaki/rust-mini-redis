use thiserror::Error;

#[derive(Error, Debug)]
pub enum RespError {
    #[error("Something went wrong")]
    InternalError(#[from] std::io::Error),

    #[error("Invalid identifier")]
    InvalidIdentifier,

    #[error("Invalid Data")]
    InvalidData,

    #[error("Invalid Command")]
    InvalidCommand,
}
