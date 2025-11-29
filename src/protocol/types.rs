use thiserror::Error;
use bytes::Bytes;

#[derive(Debug, Clone, PartialEq)]
pub enum RespValue {
    SimpleString(Bytes),
    Error(Bytes),
    Integer(i64),
    BulkString(Option<Bytes>),
    Array(Option<Vec<RespValue>>),
    Null
}

#[derive(Error, Debug)]
pub enum RespError {
    #[error("Something went wrong")]
    InternalError(#[from] std::io::Error),

    #[error("Invalid identifier")]
    InvalidIdentifier,

    #[error("Invalid Data")]
    InvalidData,
}
