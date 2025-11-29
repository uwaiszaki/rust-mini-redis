use bytes::Bytes;

use super::command::{Command, Response};
use super::errors::CommandError;
use crate::utils;
use crate::storage::Db;
use crate::types::RespValue;

pub struct Get {}

impl Command for Get {
    async fn execute(&self, db: &Db, args: &Vec<RespValue>) -> Result<RespValue, CommandError> {
        let key = utils::extract_bytes(&args[0]).map_err(|_| CommandError::InvalidArguments)?;
        let value = db.get(key).await?;
        Ok(RespValue::BulkString(value))
    }

}