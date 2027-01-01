use interprocess::local_socket::{ConnectOptions, GenericFilePath, ToFsName, tokio::Stream};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

const MAX_MESSAGE_SIZE: u32 = 1024 * 1024;

async fn connect_to_daemon(sock_name: String) -> std::io::Result<Stream> {
    let name = sock_name.to_fs_name::<GenericFilePath>()?;

    ConnectOptions::new().name(name).connect_tokio().await
}

pub async fn write_frame<W, T>(writer: &mut W, message: &T) -> std::io::Result<()>
where
    W: AsyncWrite + Unpin,
    T: serde::Serialize,
{
    let payload = serde_json::to_vec(message).map_err(std::io::Error::other)?;

    let len = u32::try_from(payload.len()).map_err(std::io::Error::other)?;

    if len > MAX_MESSAGE_SIZE {
        return Err(std::io::Error::other("Message too large"));
    }

    writer.write_u32(len).await?;
    writer.write_all(&payload).await?;
    writer.flush().await?;

    Ok(())
}

pub async fn read_frame<R, T>(reader: &mut R) -> std::io::Result<T>
where
    R: AsyncRead + Unpin,
    T: serde::de::DeserializeOwned,
{
    let len = reader.read_u32().await?;

    if len > MAX_MESSAGE_SIZE {
        return Err(std::io::Error::other("Message too large"));
    }

    let mut payload = vec![0; len as usize];

    reader.read_exact(&mut payload).await?;

    serde_json::from_slice(&payload).map_err(std::io::Error::other)
}

#[derive(Serialize, Deserialize)]
pub enum IpcRequest {
    Send {
        // destination: String,
        message: String,
    },
    Status,
}

#[derive(Serialize, Deserialize)]
pub enum IpcResponse {
    Accepted,
    Status { running: bool },
    Error { message: String },
}
