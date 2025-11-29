use super::command::Command;
use super::errors::CommandError;
use crate::types::RespValue;
use crate::utils;
use crate::storage::Db;

pub struct Exists {}

impl Command for Exists {
    async fn execute(&self, db: &Db, args: &Vec<RespValue>) -> Result<RespValue, CommandError> {
        let key = utils::extract_bytes(&args[0])?;
        let value = match db.get(key).await? {
            Some(_) => 1,
            None => 0
        };
        Ok(RespValue::Integer(value))
    }
}