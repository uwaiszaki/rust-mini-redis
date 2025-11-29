use bytes::Bytes;

use super::command::Command;
use crate::{storage::Db, types::RespValue};
use super::errors::CommandError;
use crate::utils;

pub struct Delete {}

impl Command for Delete {
    async fn execute(&self, db: &Db, args: &Vec<RespValue>) -> Result<RespValue, CommandError> {
        let key = utils::extract_bytes(&args[0])?;

        db.del(key).await;

        Ok(RespValue::SimpleString(Bytes::from("Ok")))
    }
}
