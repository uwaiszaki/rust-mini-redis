use std::io::Error;

use tokio;
use mini_redis::net::run_server;

#[tokio::main]
async fn main() -> Result<(), Error> {
    println!("Hello, world!");
    run_server().await?;

    Ok(())
}
