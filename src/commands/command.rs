use super::errors::CommandError;
use crate::errors::ArgumentError;
use crate::{storage::Db, types::RespValue};

pub trait Command {
    fn validate<'a>(&self, args: &'a RespValue) -> Result<&'a Vec<RespValue>, CommandError> {
        match args {
            RespValue::Array(Some(items)) if !items.is_empty() => Ok(items),
            _ => Err(CommandError::InvalidArguments(ArgumentError::NotEnoughArguments))
        }
    }

    async fn call(&self, db: &Db, args: &RespValue) -> Result<RespValue, CommandError> {
        let validated_args = self.validate(args)?;
        self.execute(db, validated_args).await
    }

    async fn execute(&self, db: &Db, args: &Vec<RespValue>) -> Result<RespValue, CommandError>;
}
