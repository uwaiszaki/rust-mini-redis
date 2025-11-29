use bytes::Bytes;
use tokio::{io::AsyncReadExt, net::TcpListener};
use std::io::Error;
use serde::{Deserialize, Serialize};
use tokio_util::codec::{Framed, Decoder, Encoder};
use futures::{StreamExt, SinkExt};
use crate::{protocol::{RespCodec}, types::RespValue};
use crate::utils::extract_bytes;
use crate::commands::{self, Command};

#[derive(Serialize, Deserialize, Debug)]
pub struct User {
    pub name: String,
    pub age: u8
}

pub async fn run_server() -> Result<(), Error> {
    let listner = TcpListener::bind("127.0.0.1:8080").await?;

    loop {
        let (socket, _) = listner.accept().await?;

        tokio::spawn(async move {
            let codec = RespCodec {};
            let mut framer= Framed::new(socket, codec);

            while let Some(Ok(resp_value)) = framer.next().await {
                let response = match resp_value {
                    RespValue::SimpleString(cmd) | RespValue::BulkString(Some(cmd)) => {
                        match cmd.as_ref() {
                            b"PING" => Ok(RespValue::SimpleString(Bytes::from("PONG"))),
                            b"QUIT" => {
                                // framer.send(RespValue::SimpleString(Bytes::from("OK"))).await?;
                                break;  // Close connection
                            }
                            _ => Err("ERR unknown command")
                        }

                    },
                    RespValue::Array(Some(items)) if !items.is_empty() => {
                        let cmd = extract_bytes(&items[0]);
                        Ok(RespValue::Null)
                    },
                    _ => Err("Err unknown command")
                };

            }
        });
    }

    Ok(())
}


async fn get_command(items: &[RespValue]) -> Result<dyn Command, String> {
    let cmd_name = extract_bytes(&items[0])
        .map_err(|e| format!("ERR {}", e))?;
    
    match cmd_name.as_ref() {
        b"GET" => commands::Get,
        b"SET" => commands::Set,
        b"DEL" => commands::Delete,
        b"EXIST" => commands::Exists,
        _ => Err("ERR unknown command".to_string())
    }
}