use bytes::Bytes;

use super::errors::ArgumentError;
use super::types::RespValue;


pub fn extract_bytes(value: &RespValue) -> Result<&Bytes, ArgumentError> {
    match value {
        RespValue::BulkString(Some(bytes)) => Ok(bytes),
        RespValue::SimpleString(bytes) => Ok(bytes),
        _ => Err(ArgumentError::InvalidArgument),
    }
}

pub fn parse_int(src: &[u8]) -> Result<i64, ArgumentError> {
    std::str::from_utf8(src)
        .map_err(|_| ArgumentError::InvalidUtf8)?
        .parse::<i64>()
        .map_err(|_| ArgumentError::NotAnInteger)
}