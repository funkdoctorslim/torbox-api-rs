//! Transport-level retry behaviour.
//!
//! These tests drive the client against a hand-rolled TCP server so a
//! connection can be dropped or a body truncated mid-flight, which `mockito`
//! cannot simulate.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::error::TorBoxError;

const STATS_BODY: &str =
    r#"{"success":true,"detail":"ok","data":{"active_torrents":100,"total_users":42}}"#;

/// One scripted reply, consumed by one accepted connection.
enum Reply {
    /// Take the request, then close the connection without answering.
    CloseWithoutResponse,
    /// Announce a 4 KiB body but only send a fragment of it.
    TruncatedBody,
    /// Answer with a complete JSON envelope.
    Json(&'static str),
}

struct ScriptedServer {
    base_url: String,
    connections: Arc<AtomicUsize>,
}

impl ScriptedServer {
    /// Serves `script` in order, one connection per entry.
    async fn spawn(script: Vec<Reply>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("local address");
        let connections = Arc::new(AtomicUsize::new(0));
        let served = Arc::clone(&connections);

        tokio::spawn(async move {
            for reply in script {
                let Ok((mut socket, _)) = listener.accept().await else {
                    return;
                };
                served.fetch_add(1, Ordering::SeqCst);

                // Drain the request head so the client has actually sent it.
                let mut buffer = [0u8; 8192];
                let _ = socket.read(&mut buffer).await;

                let payload = match reply {
                    Reply::CloseWithoutResponse => None,
                    Reply::TruncatedBody => Some(
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 4096\r\n\r\n{\"success\":"
                            .to_string(),
                    ),
                    Reply::Json(body) => Some(format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    )),
                };

                if let Some(payload) = payload {
                    let _ = socket.write_all(payload.as_bytes()).await;
                    let _ = socket.flush().await;
                }
                let _ = socket.shutdown().await;
            }
        });

        Self {
            base_url: format!("http://{addr}/v1/api/"),
            connections,
        }
    }

    fn connections(&self) -> usize {
        self.connections.load(Ordering::SeqCst)
    }
}

fn client(server: &ScriptedServer, max_retries: u32) -> TorBoxClient {
    TorBoxClient::builder()
        .api_key("test_key")
        .base_url(server.base_url.as_str())
        .unwrap()
        .timeout(Duration::from_secs(5))
        .connect_timeout(Duration::from_secs(2))
        .max_retries(max_retries)
        .build()
        .unwrap()
}

#[tokio::test]
async fn test_retries_dropped_connection_on_get() {
    let server =
        ScriptedServer::spawn(vec![Reply::CloseWithoutResponse, Reply::Json(STATS_BODY)]).await;

    let stats = client(&server, 1).general().stats().await.unwrap();

    assert_eq!(stats.active_torrents, Some(100));
    assert_eq!(server.connections(), 2, "the dropped connection is retried");
}

#[tokio::test]
async fn test_retries_truncated_body_on_get() {
    let server = ScriptedServer::spawn(vec![Reply::TruncatedBody, Reply::Json(STATS_BODY)]).await;

    let stats = client(&server, 1).general().stats().await.unwrap();

    assert_eq!(stats.total_users, Some(42));
    assert_eq!(
        server.connections(),
        2,
        "the truncated body is re-requested"
    );
}

#[tokio::test]
async fn test_does_not_retry_dropped_connection_on_mutation() {
    let server =
        ScriptedServer::spawn(vec![Reply::CloseWithoutResponse, Reply::Json(STATS_BODY)]).await;

    // `checkcached` is a POST with a JSON body: the server may already have
    // applied it, so the request must not be replayed.
    let err = client(&server, 1)
        .torrents()
        .check_cached(&["0123456789abcdef"], false)
        .await
        .unwrap_err();

    assert!(matches!(err, TorBoxError::Transport(_)), "got: {err:?}");
    assert_eq!(server.connections(), 1, "mutations are sent at most once");
}

#[tokio::test]
async fn test_no_retry_when_max_retries_is_zero() {
    let server =
        ScriptedServer::spawn(vec![Reply::CloseWithoutResponse, Reply::Json(STATS_BODY)]).await;

    let err = client(&server, 0).general().stats().await.unwrap_err();

    assert!(matches!(err, TorBoxError::Transport(_)), "got: {err:?}");
    assert_eq!(server.connections(), 1);
}
