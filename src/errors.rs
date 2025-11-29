use thiserror::Error;

#[derive(Error, Debug)]
pub enum ArgumentError {
    #[error("Not enough arguments")]
    NotEnoughArguments,

    #[error("invalid utf8")]
    InvalidUtf8,

    #[error("Not an integer")]
    NotAnInteger,

    #[error("Invalid argument used")]
    InvalidArgument
}