use tokio::{io::AsyncReadExt, net::TcpListener};
use std::io::Error;
use serde_json;
use serde::{Deserialize, Serialize};
use tokio::io::{BufReader};
use tokio_util::codec::{Framed, Decoder, Encoder};
use futures::{StreamExt, SinkExt};
use crate::protocol::{RespCodec, RespValue};

#[derive(Serialize, Deserialize, Debug)]
pub struct User {
    pub name: String,
    pub age: u8
}

pub async fn run_server() -> Result<(), Error> {
    let listner = TcpListener::bind("127.0.0.1:8080").await?;
    let codec = RespCodec {};

    loop {
        let (socket, _) = listner.accept().await?;

        tokio::spawn(async move {
            let mut framer= Framed::new(socket, codec);

            framer.next();
        });
    }
    let mut reader = BufReader::new(stream);

    let mut data = String::new();
    reader.read_to_string(&mut data).await?;


    println!("Data = {}", data);

    let user: User = serde_json::from_str(&data).unwrap();
    println!("User {}, age {}", user.name, user.age);

    Ok(())
}