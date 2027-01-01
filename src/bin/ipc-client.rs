use std::env;

use anyhow::{Result, anyhow};
use interprocess::local_socket::tokio::Stream;
use interprocess::local_socket::{self, GenericFilePath, ToFsName};

use iroh_ping::ipc::protocol::{IpcRequest, write_frame};

#[tokio::main]

async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let mut args = env::args().skip(1);

    let msg = args
        .next()
        .ok_or_else(|| anyhow!("expected message as the first argument"))?;

    let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR")
        .ok_or_else(|| anyhow::anyhow!("XDG_RUNTIME_DIR is not set"))?;

    let socket_path = std::path::PathBuf::from(runtime_dir).join("post.sock");
    let name = socket_path.to_fs_name::<GenericFilePath>()?;
    let sender = local_socket::ConnectOptions::new().name(name);

    let mut stream = sender.connect_tokio().await?;
    write_frame::<Stream, IpcRequest>(&mut stream, &IpcRequest::Send { message: msg }).await?;

    Ok(())
}
