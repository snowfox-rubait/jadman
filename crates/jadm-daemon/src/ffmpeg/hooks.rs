use anyhow::{Result, anyhow};
use std::path::Path;

async fn run_ffmpeg(args: &[&str]) -> Result<()> {
    let output = tokio::process::Command::new("ffmpeg")
        .args(args)
        .output()
        .await?;
    if output.status.success() {
        Ok(())
    } else {
        Err(anyhow!(
            "ffmpeg failed: {}",
            String::from_utf8_lossy(&output.stderr)
                .lines()
                .last()
                .unwrap_or("unknown error")
        ))
    }
}

pub async fn extract_thumbnail(input: &Path, output: &Path) -> Result<()> {
    run_ffmpeg(&[
        "-y",
        "-i",
        &input.to_string_lossy(),
        "-ss",
        "00:00:01",
        "-vframes",
        "1",
        &output.to_string_lossy(),
    ])
    .await
}

#[allow(dead_code)]
pub async fn remux_to_mp4(input: &Path, output: &Path) -> Result<()> {
    run_ffmpeg(&[
        "-y",
        "-i",
        &input.to_string_lossy(),
        "-codec",
        "copy",
        &output.to_string_lossy(),
    ])
    .await
}
