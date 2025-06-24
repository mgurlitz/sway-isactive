use tokio::net::{UnixListener, UnixStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::error::Error;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use redis::aio::MultiplexedConnection;
use redis::AsyncCommands;

async fn connect_redis() -> redis::RedisResult<MultiplexedConnection> {
    let client = redis::Client::open("redis://:password@redis")?;
    let connection = client.get_multiplexed_async_connection().await?;
    Ok(connection)
}

async fn check_swaysock() -> std::io::Result<bool> {
    let user_id = unsafe { libc::getuid() };
    let mut entries = tokio::fs::read_dir(format!("/run/user/{}", user_id)).await?;
    while let Ok(Some(entry)) = entries.next_entry().await {
        if let Some(name) = entry.path().file_name().map(|i| i.to_string_lossy()) {
            if name.starts_with("sway-ipc.") && name.ends_with(".sock") {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() > 1 {
        if args[1] == "--loop" {
            loop {
                set().await?;
                tokio::time::sleep(tokio::time::Duration::from_secs(120)).await;
            }
        } else {
            get().await?;
        }
    } else {
        set().await?;
    }

    Ok(())
}

async fn get() -> Result<(), Box<dyn Error>> {
    let mut redis = connect_redis().await?;
    let result: Option<String> = redis.get("sway-isactive").await?;
    std::process::exit(if result.map(|i| i == "1").unwrap_or(false) { 0 } else { 1 });
}

async fn set() -> Result<(), Box<dyn Error>> {
    let mut redis = connect_redis().await?;

    let result = check_swaysock().await;
    if let Err(e) = result {
        eprintln!("Failed to get swaysock status: {}", e);
        redis.del::<_, ()>("sway-isactive").await?;
        std::process::exit(1);
    };

    let byte = if result.unwrap() {
        "1"
    } else {
        "0"
    };
    redis.set_ex::<&str, &str, ()>("sway-isactive", byte, 180).await?;
    Ok(())
}
