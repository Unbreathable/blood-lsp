use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, Command};
use tokio::sync::{oneshot, Mutex};
use tower_lsp::lsp_types::PublishDiagnosticsParams;
use tower_lsp::Client;
use tracing::{debug, info, warn};

/// Bidirectional async JSON-RPC client wrapping the native `blood lsp` compiler server.
///
/// Streams `textDocument/publishDiagnostics` directly to the editor client and proxies
/// compiler-exact queries (`hover`, `definition`, `documentSymbol`, `workspaceSymbol`,
/// `foldingRange`) with bounded timeouts and clean degradation when `blood` is unavailable.
pub struct UpstreamClient {
    stdin: Arc<Mutex<ChildStdin>>,
    pending: Arc<Mutex<HashMap<i64, oneshot::Sender<Value>>>>,
    next_id: AtomicI64,
    server_version: Option<String>,
    _child: Arc<Mutex<Child>>,
}

impl UpstreamClient {
    /// Spawn `blood lsp` in `workspace_root`, send `initialize`/`initialized`, and start reading
    /// responses + notifications in the background.
    pub async fn start(
        blood_bin: &str,
        workspace_root: Option<&Path>,
        root_uri: Option<String>,
        client: Client,
    ) -> Option<Self> {
        let mut cmd = Command::new(blood_bin);
        cmd.arg("lsp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);

        if let Some(root) = workspace_root {
            if root.is_dir() {
                cmd.current_dir(root);
            }
        }

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(err) => {
                warn!(
                    blood_bin,
                    %err,
                    "failed to spawn native `blood lsp`; continuing in standalone mode"
                );
                return None;
            }
        };

        let stdin = child.stdin.take()?;
        let stdout = child.stdout.take()?;

        let pending: Arc<Mutex<HashMap<i64, oneshot::Sender<Value>>>> =
            Arc::new(Mutex::new(HashMap::new()));
        let pending_reader = Arc::clone(&pending);
        let client_reader = client.clone();

        tokio::spawn(async move {
            read_loop(stdout, pending_reader, client_reader).await;
        });

        let mut upstream = Self {
            stdin: Arc::new(Mutex::new(stdin)),
            pending,
            next_id: AtomicI64::new(1),
            server_version: None,
            _child: Arc::new(Mutex::new(child)),
        };

        let init_params = json!({
            "processId": std::process::id(),
            "rootUri": root_uri,
            "capabilities": {
                "textDocument": {
                    "publishDiagnostics": { "versionSupport": true },
                    "hover": { "contentFormat": ["markdown", "plaintext"] },
                    "documentSymbol": { "hierarchicalDocumentSymbolSupport": true },
                    "foldingRange": {}
                }
            }
        });

        match upstream
            .request("initialize", init_params, Duration::from_secs(10))
            .await
        {
            Some(resp) => {
                upstream.server_version = resp
                    .pointer("/result/serverInfo/version")
                    .and_then(Value::as_str)
                    .map(ToString::to_string);
                info!(
                    version = upstream.server_version.as_deref().unwrap_or("unknown"),
                    "connected to native `blood lsp`"
                );
                upstream.notify("initialized", json!({})).await;
                Some(upstream)
            }
            None => {
                warn!(
                    "native `blood lsp` did not answer initialize in time; continuing standalone"
                );
                None
            }
        }
    }

    pub fn server_version(&self) -> Option<&str> {
        self.server_version.as_deref()
    }

    pub async fn notify(&self, method: &str, params: Value) {
        let msg = json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params,
        });
        if let Err(err) = self.write_frame(&msg).await {
            debug!(method, %err, "failed to send notification to upstream `blood lsp`");
        }
    }

    pub async fn request(&self, method: &str, params: Value, timeout: Duration) -> Option<Value> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = oneshot::channel();
        {
            let mut map = self.pending.lock().await;
            map.insert(id, tx);
        }

        let msg = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        });

        if let Err(err) = self.write_frame(&msg).await {
            debug!(method, %err, "failed to send request to upstream `blood lsp`");
            self.pending.lock().await.remove(&id);
            return None;
        }

        match tokio::time::timeout(timeout, rx).await {
            Ok(Ok(val)) => Some(val),
            Ok(Err(_)) => None,
            Err(_) => {
                debug!(method, id, "upstream `blood lsp` request timed out");
                self.pending.lock().await.remove(&id);
                None
            }
        }
    }

    pub async fn shutdown(&self) {
        let _ = self
            .request("shutdown", Value::Null, Duration::from_secs(2))
            .await;
        self.notify("exit", Value::Null).await;
    }

    async fn write_frame(&self, msg: &Value) -> std::io::Result<()> {
        let body = serde_json::to_vec(msg)?;
        let header = format!("Content-Length: {}\r\n\r\n", body.len());
        let mut stdin = self.stdin.lock().await;
        stdin.write_all(header.as_bytes()).await?;
        stdin.write_all(&body).await?;
        stdin.flush().await?;
        Ok(())
    }
}

async fn read_loop(
    stdout: tokio::process::ChildStdout,
    pending: Arc<Mutex<HashMap<i64, oneshot::Sender<Value>>>>,
    client: Client,
) {
    let mut reader = BufReader::new(stdout);
    loop {
        let mut content_length: Option<usize> = None;
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line).await {
                Ok(0) => return,
                Ok(_) => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        break;
                    }
                    if let Some((k, v)) = trimmed.split_once(':') {
                        if k.trim().eq_ignore_ascii_case("Content-Length") {
                            content_length = v.trim().parse::<usize>().ok();
                        }
                    }
                }
                Err(err) => {
                    debug!(%err, "upstream `blood lsp` stdout read error");
                    return;
                }
            }
        }

        let Some(len) = content_length else {
            continue;
        };
        let mut buf = vec![0u8; len];
        if let Err(err) = reader.read_exact(&mut buf).await {
            debug!(%err, "upstream `blood lsp` body read error");
            return;
        }

        let Ok(msg) = serde_json::from_slice::<Value>(&buf) else {
            continue;
        };

        if let Some(id) = msg.get("id").and_then(Value::as_i64) {
            if let Some(tx) = pending.lock().await.remove(&id) {
                let _ = tx.send(msg);
            }
        } else if let Some(method) = msg.get("method").and_then(Value::as_str) {
            if method == "textDocument/publishDiagnostics" {
                if let Some(params) = msg.get("params").cloned() {
                    if let Ok(diag_params) =
                        serde_json::from_value::<PublishDiagnosticsParams>(params)
                    {
                        client
                            .publish_diagnostics(
                                diag_params.uri,
                                diag_params.diagnostics,
                                diag_params.version,
                            )
                            .await;
                    }
                }
            }
        }
    }
}
