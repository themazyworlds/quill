use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::paths::{get_events_socket_path, get_primary_socket_path};

static REQUEST_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Serialize)]
struct RpcRequest<'a> {
    id: u64,
    action: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    params: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct RpcResponse {
    #[allow(dead_code)]
    id: Option<u64>,
    success: bool,
    data: Option<Value>,
    result: Option<Value>,
    error: Option<String>,
}

pub struct UnixSocketClient {
    primary_socket: PathBuf,
    events_socket: PathBuf,
}

impl Default for UnixSocketClient {
    fn default() -> Self {
        Self::new()
    }
}

impl UnixSocketClient {
    pub fn new() -> Self {
        Self {
            primary_socket: get_primary_socket_path(),
            events_socket: get_events_socket_path(),
        }
    }

    /// Send a request to the daemon over the primary Unix domain socket.
    pub fn request(&self, action: &str, params: Option<Value>) -> Result<Value, String> {
        let mut stream = match UnixStream::connect(&self.primary_socket) {
            Ok(s) => s,
            Err(err) => {
                if err.kind() == std::io::ErrorKind::NotFound
                    || err.kind() == std::io::ErrorKind::ConnectionRefused
                {
                    return Err("Textile daemon is not running. Start it with 'systemctl --user start textile' or 'quill daemon run'.".to_string());
                }
                return Err(format!(
                    "Failed to connect to Textile daemon at '{}': {err}",
                    self.primary_socket.display()
                ));
            }
        };

        let req_id = REQUEST_COUNTER.fetch_add(1, Ordering::SeqCst);
        let req = RpcRequest {
            id: req_id,
            action,
            params,
        };

        let mut payload = serde_json::to_vec(&req).map_err(|e| e.to_string())?;
        payload.push(b'\n');

        stream.write_all(&payload).map_err(|e| e.to_string())?;

        let mut reader = BufReader::with_capacity(1024, stream);
        let mut response_line = String::new();
        reader
            .read_line(&mut response_line)
            .map_err(|e| format!("Failed to read response from daemon: {e}"))?;

        if response_line.trim().is_empty() {
            return Err("Daemon closed connection without responding.".to_string());
        }

        let resp: RpcResponse = serde_json::from_str(&response_line)
            .map_err(|e| format!("Invalid JSON response from daemon: {e}"))?;

        if !resp.success {
            return Err(resp
                .error
                .unwrap_or_else(|| "Unknown daemon error".to_string()));
        }

        Ok(resp.data.or(resp.result).unwrap_or(Value::Null))
    }

    /// Stream events continuously from the dedicated event broadcast socket.
    pub fn stream_events<F>(&self, callback: F) -> Result<(), String>
    where
        F: Fn(Value),
    {
        if !self.events_socket.exists() {
            return Err("Textile daemon event socket not found. Start daemon first.".to_string());
        }

        let stream = UnixStream::connect(&self.events_socket).map_err(|err| {
            format!(
                "Failed to connect to Textile events socket at '{}': {err}",
                self.events_socket.display()
            )
        })?;

        let reader = BufReader::new(stream);
        for line in reader.lines() {
            match line {
                Ok(l) => {
                    let trimmed = l.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    if let Ok(val) = serde_json::from_str::<Value>(trimmed) {
                        callback(val);
                    }
                }
                Err(err) => return Err(format!("Event stream disconnected: {err}")),
            }
        }

        Ok(())
    }
}
