use crate::aria2::types::{Aria2Request, Aria2Response, Aria2Status};
use anyhow::{Result, anyhow};
use reqwest::Client;
use serde_json::json;

#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait Aria2ClientTrait: Send + Sync {
    async fn add_uri(&self, uri: &str, options: serde_json::Value) -> Result<String>;
    async fn add_torrent(&self, torrent_base64: &str, options: serde_json::Value)
    -> Result<String>;
    async fn tell_status(&self, gid: &str) -> Result<Aria2Status>;
    async fn pause(&self, gid: &str) -> Result<String>;
    async fn unpause(&self, gid: &str) -> Result<String>;
    async fn remove(&self, gid: &str) -> Result<String>;
    async fn change_global_option(&self, options: serde_json::Value) -> Result<String>;
}

/// Minimal RFC 4648 base64 encoder for `aria2.addTorrent` payloads.
pub fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        out.push(TABLE[(b[0] >> 2) as usize] as char);
        out.push(TABLE[(((b[0] & 3) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(((b[1] & 15) << 2) | (b[2] >> 6)) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(b[2] & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// Arguments for an aria2c process spawned and owned by JADMan.
///
/// The RPC listener stays on loopback, cross-origin browser calls stay off,
/// and every spawned instance requires the per-run secret.
pub fn aria2_spawn_args(secret: &str) -> Vec<String> {
    vec![
        "--enable-rpc".to_string(),
        "--rpc-listen-all=false".to_string(),
        "--rpc-allow-origin-all=false".to_string(),
        format!("--rpc-secret={secret}"),
    ]
}

pub struct Aria2Client {
    client: Client,
    url: String,
    secret: Option<String>,
}

impl Aria2Client {
    pub fn new(url: String, secret: Option<String>) -> Self {
        Self {
            client: Client::new(),
            url,
            secret,
        }
    }

    async fn call<T: for<'de> serde::Deserialize<'de>>(
        &self,
        method: &str,
        params: Vec<serde_json::Value>,
    ) -> Result<T> {
        let mut final_params = Vec::new();
        if let Some(ref secret) = self.secret {
            final_params.push(json!(format!("token:{}", secret)));
        }
        for p in params {
            final_params.push(p);
        }

        let request = Aria2Request {
            jsonrpc: "2.0".to_string(),
            id: "jadm".to_string(),
            method: format!("aria2.{}", method),
            params: final_params,
        };

        let response: Aria2Response<T> = self
            .client
            .post(&self.url)
            .json(&request)
            .send()
            .await?
            .json()
            .await?;

        if let Some(error) = response.error {
            return Err(anyhow!("Aria2 error {}: {}", error.code, error.message));
        }

        response
            .result
            .ok_or_else(|| anyhow!("Empty result from aria2"))
    }
}

#[async_trait::async_trait]
impl Aria2ClientTrait for Aria2Client {
    async fn add_uri(&self, uri: &str, options: serde_json::Value) -> Result<String> {
        self.call("addUri", vec![json!([uri]), options]).await
    }

    async fn add_torrent(
        &self,
        torrent_base64: &str,
        options: serde_json::Value,
    ) -> Result<String> {
        self.call(
            "addTorrent",
            vec![json!(torrent_base64), json!([]), options],
        )
        .await
    }

    async fn tell_status(&self, gid: &str) -> Result<Aria2Status> {
        self.call("tellStatus", vec![json!(gid)]).await
    }

    async fn pause(&self, gid: &str) -> Result<String> {
        self.call("pause", vec![json!(gid)]).await
    }

    async fn unpause(&self, gid: &str) -> Result<String> {
        self.call("unpause", vec![json!(gid)]).await
    }

    async fn remove(&self, gid: &str) -> Result<String> {
        self.call("remove", vec![json!(gid)]).await
    }

    async fn change_global_option(&self, options: serde_json::Value) -> Result<String> {
        self.call("changeGlobalOption", vec![options]).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_encode_matches_rfc4648() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn spawn_args_keep_rpc_loopback_and_authenticated() {
        let args = aria2_spawn_args("test-secret");
        assert!(args.iter().any(|a| a == "--enable-rpc"));
        assert!(args.iter().any(|a| a == "--rpc-listen-all=false"));
        assert!(args.iter().any(|a| a == "--rpc-allow-origin-all=false"));
        assert!(args.iter().any(|a| a == "--rpc-secret=test-secret"));
        assert!(!args.iter().any(|a| a.contains("listen-all=true")));
        assert!(!args.iter().any(|a| a.contains("allow-origin-all=true")));
    }
}
