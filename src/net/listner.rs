use bytes::Bytes;
use tokio::net::TcpListener;
use std::io::Error;

use tokio_util::codec::Framed;
use futures::{StreamExt, SinkExt};
use crate::protocol::RespCodec;
use crate::types::RespValue;
use crate::storage::Db;
use crate::utils::extract_bytes;
use crate::commands::{Command, Get, Set, Delete, Exists};

pub async fn run_server() -> Result<(), Error> {
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    let db = Db::new();

    println!("Mini-Redis server listening on 127.0.0.1:8080");

    loop {
        let (socket, addr) = listener.accept().await?;
        let db = db.clone();

        println!("New connection from: {}", addr);

        tokio::spawn(async move {
            let codec = RespCodec {};
            let mut framer = Framed::new(socket, codec);

            while let Some(result) = framer.next().await {
                match result {
                    Ok(resp_value) => {
                        let response = match &resp_value {
                            // Handle PING as SimpleString (inline command)
                            RespValue::SimpleString(cmd) if cmd.as_ref() == b"PING" => {
                                Ok(RespValue::SimpleString(Bytes::from("PONG")))
                            }
                            // Handle PING as Array (redis-cli format)
                            RespValue::Array(Some(items)) if items.len() == 1 => {
                                match &items[0] {
                                    RespValue::BulkString(Some(cmd)) | RespValue::SimpleString(cmd) 
                                        if cmd.as_ref() == b"PING" => {
                                        Ok(RespValue::SimpleString(Bytes::from("PONG")))
                                    }
                                    RespValue::BulkString(Some(cmd)) | RespValue::SimpleString(cmd)
                                        if cmd.as_ref() == b"QUIT" => {
                                        let _ = framer.send(RespValue::SimpleString(Bytes::from("OK"))).await;
                                        break;
                                    }
                                    _ => execute_command(&db, items).await
                                }
                            }
                            // Handle QUIT as SimpleString
                            RespValue::SimpleString(cmd) if cmd.as_ref() == b"QUIT" => {
                                let _ = framer.send(RespValue::SimpleString(Bytes::from("OK"))).await;
                                break;
                            }
                            // All other array commands
                            RespValue::Array(Some(items)) if !items.is_empty() => {
                                execute_command(&db, items).await
                            }
                            _ => Err("ERR invalid request".to_string())
                        };

                        // Convert Result to RespValue
                        let resp = match response {
                            Ok(val) => val,
                            Err(msg) => RespValue::Error(Bytes::from(msg)),
                        };

                        // Send response
                        if let Err(e) = framer.send(resp).await {
                            eprintln!("Error sending response: {}", e);
                            break;
                        }
                    }
                    Err(e) => {
                        eprintln!("Error decoding frame: {}", e);
                        break;
                    }
                }
            }

            println!("Connection closed: {}", addr);
        });
    }
}

async fn execute_command(db: &Db, items: &[RespValue]) -> Result<RespValue, String> {
    // Extract command name
    let cmd_name = extract_bytes(&items[0])
        .map_err(|e| format!("ERR {}", e))?;
    
    // Get command arguments (everything after command name)
    let args = &items[1..];
    let args_vec = args.to_vec();

    match cmd_name.as_ref() {
        b"GET" => {
            Get {}.execute(db, &args_vec).await
                .map_err(|e| format!("ERR {}", e))
        }
        b"SET" => {
            Set {}.execute(db, &args_vec).await
                .map_err(|e| format!("ERR {}", e))
        }
        b"DEL" => {
            Delete {}.execute(db, &args_vec).await
                .map_err(|e| format!("ERR {}", e))
        }
        b"EXISTS" => {
            Exists {}.execute(db, &args_vec).await
                .map_err(|e| format!("ERR {}", e))
        }
        _ => Err(format!("ERR unknown command '{}'", 
            String::from_utf8_lossy(cmd_name.as_ref())))
    }
}