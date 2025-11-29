use bytes::Bytes;

use super::command::{Command};
use super::errors::CommandError;
use crate::types::RespValue;
use crate::errors::ArgumentError;
use crate::utils;


pub struct Set {}

impl Command for Set {
    async fn execute(&self, db: &crate::storage::Db, args: &Vec<RespValue>) -> Result<RespValue, CommandError> {
        if args.len() < 2 {
            return Err(CommandError::InvalidArguments(ArgumentError::InvalidArgument));
        }

        let key = utils::extract_bytes(&args[0])?;
        let value = utils::extract_bytes(&args[1])?;
        let ttl = match args.get(2) {
            Some(ttl_resp_value) => {
                let ttl_bytes = utils::extract_bytes(ttl_resp_value)?;
                let parsed = utils::parse_int(ttl_bytes)?;
                Some(parsed)
            }
            None => None,
        };

        db.set(key, value, ttl).await;

        Ok(RespValue::SimpleString(Bytes::from("Ok")))
    }
}
