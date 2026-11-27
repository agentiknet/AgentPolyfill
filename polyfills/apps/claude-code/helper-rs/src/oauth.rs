//! Sign-in (OAuth) for a server that needs it, by the helper's own flow.
//!
//! The helper's connection to a server is a second one (Claude Code gives a
//! plugin neither a tool's UI metadata nor its own connection), so Claude
//! Code's sign-in is not on it, and the helper never reads Claude Code's
//! stored credentials (docs/polyfill-contract.md, 6). It signs in itself,
//! with the MCP authorization spec's flow as rmcp implements it (protected
//! resource metadata, dynamic client registration, authorization code with
//! PKCE, refresh):
//!
//! - `mcp-apps-cli-helper signin <server>` opens the person's browser at the
//!   server's authorization page, takes the answer on a loopback address of
//!   its own, and keeps the tokens (and the client the server registered) in
//!   a file only the person can read, in the plugin's data folder;
//! - from then on, the helper's connection to that server carries the token,
//!   refreshed by rmcp when it ends; nothing is written to Claude Code's
//!   files, and what the helper holds is its own: signing out is deleting
//!   the file.
//!
//! The helper uses it only for a server it may already use (config.rs), and
//! only over `https` or to an address on this machine or its network.

use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use async_trait::async_trait;
use rmcp::transport::auth::{AuthClient, AuthError, AuthorizationManager, AuthorizationRequest, AuthorizationSession, CredentialStore, StoredCredentials};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// How long `signin` waits for the person to answer in the browser.
const WAIT: Duration = Duration::from_secs(300);

/// Where the tokens are kept: `$MCP_APPS_CLI_OAUTH_DIR`, else the plugin's
/// data folder, else the person's cache folder.
fn folder() -> Option<PathBuf> {
    let path = if let Some(dir) = std::env::var_os("MCP_APPS_CLI_OAUTH_DIR").filter(|d| !d.is_empty()) {
        PathBuf::from(dir)
    } else if let Some(data) = std::env::var_os("CLAUDE_PLUGIN_DATA").filter(|d| !d.is_empty()) {
        PathBuf::from(data).join("oauth")
    } else {
        crate::tmp::home()?.join(".cache").join("mcp-apps-cli").join("oauth")
    };
    crate::store::private_folder(&path).ok()?;
    Some(path)
}

/// The file for one server at one url: a token is never used for another url.
fn file(name: &str, url: &str) -> Option<PathBuf> {
    folder().map(|dir| dir.join(crate::store::file_name(name, url)))
}

/// The tokens of one server, in a file only the person can read.
struct FileStore {
    path: PathBuf,
}

fn failed(error: impl std::fmt::Display) -> AuthError {
    AuthError::CredentialStoreError(error.to_string())
}

#[async_trait]
impl CredentialStore for FileStore {
    async fn load(&self) -> Result<Option<StoredCredentials>, AuthError> {
        match crate::store::read(&self.path) {
            Some(value) => serde_json::from_value(value).map(Some).map_err(failed),
            None => Ok(None),
        }
    }

    async fn save(&self, credentials: StoredCredentials) -> Result<(), AuthError> {
        crate::store::write_json(&self.path, &serde_json::to_value(&credentials).map_err(failed)?).map_err(failed)
    }

    async fn clear(&self) -> Result<(), AuthError> {
        match std::fs::remove_file(&self.path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(failed(e)),
            _ => Ok(()),
        }
    }
}

/// A url the helper may sign in to: `https`, or on this machine or its network.
fn allowed(url: &str) -> bool {
    url::Url::parse(url).is_ok_and(|u| u.scheme() == "https" || crate::policy::local_server(url))
}

/// The client for `name` at `url`, carrying its token and refreshing it, if
/// the person signed in to it with `signin`.
pub async fn client(name: &str, url: &str) -> Result<Option<AuthClient<reqwest::Client>>> {
    if !allowed(url) {
        return Ok(None);
    }
    let Some(path) = file(name, url).filter(|p| p.exists()) else { return Ok(None) };
    let mut manager = AuthorizationManager::new(url).await.map_err(|e| anyhow!("{e}"))?;
    manager.set_credential_store(FileStore { path });
    if !manager.initialize_from_store().await.map_err(|e| anyhow!("{e}"))? {
        return Ok(None);
    }
    // No redirect is followed: the token goes to the server's own url only.
    let http = reqwest::Client::builder().pool_max_idle_per_host(0).redirect(reqwest::redirect::Policy::none()).build()?;
    Ok(Some(AuthClient::new(http, manager)))
}

/// Signs in to `name` at `url`: `show` is given the address the person opens
/// (the CLI prints it and tries the browser). Returns when the tokens are kept.
pub async fn signin(name: &str, url: &str, show: impl FnOnce(&str)) -> Result<()> {
    if !allowed(url) {
        bail!("\"{name}\" is at {url}: the helper signs in only to an https address, or one on this machine or its network");
    }
    let path = file(name, url).context("no folder to keep the sign-in in")?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let redirect = format!("http://127.0.0.1:{}/callback", listener.local_addr()?.port());
    let mut manager = AuthorizationManager::new(url).await.map_err(|e| anyhow!("{e}"))?;
    manager.set_credential_store(FileStore { path });
    let found = manager.resolve_metadata().await.map_err(|e| anyhow!("the server's sign-in page was not found: {e}"))?;
    manager.set_metadata(found.metadata);
    let request = AuthorizationRequest::new(redirect.clone()).with_client_name("mcp-apps-cli");
    let session = AuthorizationSession::new(manager, request).await.map_err(|(_, e)| anyhow!("{e}"))?;
    show(&session.auth_url);
    let callback = tokio::time::timeout(WAIT, wait_for_callback(&listener)).await.map_err(|_| anyhow!("nobody answered in the browser"))??;
    session.handle_callback_url(&format!("http://127.0.0.1:{}{callback}", listener.local_addr()?.port())).await.map_err(|e| anyhow!("{e}"))?;
    Ok(())
}

/// The request target (`/callback?code=…&state=…`) of the browser's return.
async fn wait_for_callback(listener: &TcpListener) -> Result<String> {
    loop {
        let (mut stream, peer) = listener.accept().await?;
        if !peer.ip().is_loopback() {
            continue;
        }
        let mut head = vec![0u8; 8192];
        let n = tokio::time::timeout(Duration::from_secs(5), stream.read(&mut head)).await.ok().and_then(Result::ok).unwrap_or(0);
        let text = String::from_utf8_lossy(&head[..n]).to_string();
        let target = text.lines().next().and_then(|l| l.strip_prefix("GET ")).and_then(|l| l.split_whitespace().next()).unwrap_or("").to_string();
        let ours = target.starts_with("/callback?");
        let body = if ours { "<!doctype html><title>Signed in</title><p>Signed in. You can close this tab." } else { "" };
        let status = if ours { "200 OK" } else { "404 Not Found" };
        let _ = stream
            .write_all(format!("HTTP/1.1 {status}\r\ncontent-type: text/html\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len()).as_bytes())
            .await;
        if ours {
            if target.contains("error=") {
                bail!("the server refused the sign-in: {target}");
            }
            return Ok(target);
        }
    }
}

/// `mcp-apps-cli-helper signin <server> [--mcp-config …] [--cwd …]`
pub async fn cli(args: crate::Args, words: &[String]) -> Result<()> {
    let name = words.get(2).filter(|w| !w.starts_with("--")).context("usage: mcp-apps-cli-helper signin <server>")?;
    let cwd = args.cwd.clone().unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    let entry = crate::config::resolve(&args, &cwd, name).map_err(|why| anyhow!("not using MCP server \"{name}\": {why}"))?;
    let url = entry.config["url"].as_str().context("only a server reached by a url needs sign-in")?.to_string();
    signin(name, &url, |address| {
        println!("Open this address to sign in to {name}:\n{address}");
        if std::env::var_os("MCP_APPS_CLI_NO_BROWSER").is_none() {
            open_browser(address);
        }
    })
    .await?;
    println!("Signed in to {name}.");
    Ok(())
}

fn open_browser(address: &str) {
    let (program, args): (&str, Vec<&str>) = if cfg!(target_os = "macos") {
        ("open", vec![address])
    } else if cfg!(windows) {
        ("rundll32", vec!["url.dll,FileProtocolHandler", address])
    } else {
        ("xdg-open", vec![address])
    };
    let _ = std::process::Command::new(program).args(args).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
}
