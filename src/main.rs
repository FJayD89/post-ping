use std::{
    env,
    ffi::OsStr,
    io::{BufReader, prelude::*},
};

use anyhow::{Result, anyhow};
use interprocess::local_socket::{
    ConnectOptions, GenericFilePath, ListenerOptions, ToFsName,
    tokio::{Stream, prelude::*},
};

use iroh_tickets::{Ticket, endpoint::EndpointTicket};
use tokio::sync::{mpsc, oneshot};

// const sock_name = "$XDG_RUNTIME_DIR/post.sock".to_fs_name()?;
//
use serde::{Deserialize, Serialize};

mod ipc;
// use ipc::

pub struct IpcServer {
    pub tx: mpsc::Sender<SendCommand>,
}

impl IpcServer {
    pub async fn run(self, sock_name: impl ToFsName<'_, OsStr>) -> Result<()> {
        let name = sock_name.to_fs_name::<GenericFilePath>()?;
        println!("IPC server started with sock at {:?}", name);

        let listener = ListenerOptions::new().name(name).create_tokio().unwrap();

        println!("IPC server listening");

        loop {
            let conn = listener.accept().await?;

            let tx_local = self.tx.clone();

            tokio::spawn(async move {
                if let Err(e) = handle_client(tx_local, conn).await {
                    eprintln!("Client error: {e}");
                }
            });
        }
    }
}

async fn handle_client(tx: mpsc::Sender<SendCommand>, mut conn: Stream) -> std::io::Result<()> {
    let request: IpcRequest = read_frame(&mut conn).await?;

    let (reply_tx, reply_rx) = oneshot::channel();

    let response = match request {
        IpcRequest::Send { message } => {
            // Submit to your IrohSender here.
            tx.send(SendCommand {
                payload: message.into_bytes(),
                reply: reply_tx,
                // reply:
            })
            .await;
            match reply_rx.await {
                Ok(Ok(())) => IpcResponse::Accepted,
                Ok(Err(e)) => IpcResponse::Error {
                    message: e.to_string(),
                },
                Err(e) => IpcResponse::Error {
                    message: e.to_string(),
                },
            }

            // IpcResponse::Accepted
        }

        IpcRequest::Status => IpcResponse::Status { running: true },
    };

    let _ = ipc::protocol::write_frame(&mut conn, &response).await;

    Ok(())
}

pub struct SendCommand {
    // pub destination: EndpointId,
    pub payload: sender::Payload,
    pub reply: oneshot::Sender<Result<()>>,
}

mod sender {
    use crate::SendCommand;
    // use std::time::{Duration, Instant};

    use iroh_tickets::endpoint::EndpointTicket;
    use tokio::sync::mpsc;

    use anyhow::Result;
    use iroh::{Endpoint, EndpointAddr, EndpointId, endpoint::Connection};

    pub type Payload = Vec<u8>;

    pub struct Sender {
        endpoint: Endpoint,
        ticket: EndpointTicket,
    }

    impl Sender {
        pub const ALPN: &[u8] = b"iroh/ping/0";
        pub fn new(endpoint: Endpoint, ticket: EndpointTicket) -> Self {
            Self { endpoint, ticket }
        }

        pub async fn connect(&self, endpoint_id: EndpointId) -> Result<Connection> {
            Ok(self.endpoint.connect(endpoint_id, Self::ALPN).await?)
        }

        pub async fn run(self, mut rx: mpsc::Receiver<SendCommand>) {
            while let Some(command) = rx.recv().await {
                let result = self
                    .send(self.ticket.endpoint_addr().clone(), command.payload)
                    .await;

                let _ = command.reply.send(result);
            }
        }

        async fn send(
            &self,
            destination: impl Into<EndpointAddr>,
            msg: Payload,
        ) -> anyhow::Result<()> {
            let conn = self.endpoint.connect(destination, Self::ALPN).await?;
            // Open a bidirectional QUIC stream
            let (mut send, mut recv) = conn.open_bi().await?;

            // let start = Instant::now();
            // Send some data to be pinged
            send.write_all(&msg).await?;

            // Signal the end of data for this particular stream
            send.finish()?;

            // read the response, which must be PONG as bytes
            let response = recv.read_to_end(256).await?;
            assert_eq!(&response, b"ACK");

            // let ping = start.elapsed();

            // Explicitly close the whole connection, as we're the last ones to receive data
            // and know there's nothing else more to do in the connection.
            conn.close(0u32.into(), b"bye!");

            // Ok(ping)
            Ok(())
        }
    }
}

use crate::{
    ipc::protocol::{IpcRequest, IpcResponse, read_frame},
    sender::Sender,
};
use iroh::{Endpoint, endpoint::presets};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let endpoint = Endpoint::bind(presets::N0).await?;

    let mut args = env::args().skip(1);

    let ticket_str = args
        .next()
        .ok_or_else(|| anyhow!("expected ticket as the second argument"))?;
    let ticket = EndpointTicket::decode_string(&ticket_str)
        .map_err(|e| anyhow!("failed to parse ticket: {}", e))?;

    let sender = Sender::new(endpoint, ticket);

    let (tx, rx) = tokio::sync::mpsc::channel(128);

    // tokio::spawn(sender.run(rx));

    let server = IpcServer { tx };
    print!("spawning server...");

    let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR")
        .ok_or_else(|| anyhow::anyhow!("XDG_RUNTIME_DIR is not set"))?;

    let socket_path = std::path::PathBuf::from(runtime_dir).join("post.sock");

    tokio::select! {
        result = server.run(socket_path) => {
            eprintln!("IPC server exited: {result:?}");
        }

        result = sender.run(rx) => {
            eprintln!("Sender worker exited: {result:?}");
        }
    }

    Ok(())
}
