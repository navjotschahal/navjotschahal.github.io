//! Minimal HTTP GET for container health checks. The runtime image has no
//! shell or curl, so the CLI does it.

use std::time::Duration;

use anyhow::{Context, bail};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

pub async fn check(addr: &str, path: &str) -> anyhow::Result<()> {
    let response = tokio::time::timeout(Duration::from_secs(3), async {
        let mut stream = TcpStream::connect(addr)
            .await
            .with_context(|| format!("connecting to {addr}"))?;
        let request =
            format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
        stream.write_all(request.as_bytes()).await?;
        let mut buffer = Vec::with_capacity(512);
        stream.read_to_end(&mut buffer).await?;
        anyhow::Ok(String::from_utf8_lossy(&buffer).into_owned())
    })
    .await
    .context("health check timed out")??;

    let status_line = response.lines().next().unwrap_or_default();
    if status_line.split_whitespace().nth(1) == Some("200") {
        Ok(())
    } else {
        bail!("unhealthy: {status_line}")
    }
}
