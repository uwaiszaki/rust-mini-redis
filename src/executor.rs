// Takes a request -> Parse the request -> Calls execute and return
use bytes::Bytes;
use crate::protocol::{RespValue, RespError};
use super::*;

pub struct Executor {}

impl Executor {
    pub fn execute(req: &RespValue) -> Result<RespValue, RespError> {
        match req {
            RespValue::Array(Some(items)) if !items.is_empty() => {
                let command = Self::parse_command(&items[0])?;

                match command.as_ref() {
                    b"GET" => { Ok(RespValue::Integer(1)) },
                    b"SET" => { Ok(RespValue::Integer(1)) },
                    _ => Err(RespError::InvalidCommand)
                }
            },
            RespValue::SimpleString(s) if s.as_ref() == b"PING" => {
                Ok(RespValue::SimpleString(Bytes::from("PONG")))
            },
            _ => Err(RespError::InvalidData)
        }
    }

    fn parse_command(item: &RespValue) -> Result<Bytes, RespError> {
        match item {
            RespValue::SimpleString(cmd) => Ok(cmd.clone()),
            RespValue::BulkString(Some(cmd)) => Ok(cmd.clone()),
            _ => Err(RespError::InvalidCommand)
        }
    }
}