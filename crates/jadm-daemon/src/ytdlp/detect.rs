use anyhow::Result;

/// Media platforms whose page URLs need yt-dlp's extractors.
const MEDIA_SITES: [&str; 17] = [
    "youtube.com",
    "youtu.be",
    "vimeo.com",
    "twitter.com",
    "x.com",
    "tiktok.com",
    "instagram.com",
    "twitch.tv",
    "reddit.com",
    "dailymotion.com",
    "nicovideo.jp",
    "bilibili.com",
    "soundcloud.com",
    "bandcamp.com",
    "mixcloud.com",
    "facebook.com",
    "fb.watch",
];

/// Platforms whose direct audio/video responses still go to yt-dlp (step 1).
const MEDIA_MIME_SITES: [&str; 9] = [
    "youtube.com",
    "youtu.be",
    "vimeo.com",
    "twitter.com",
    "x.com",
    "tiktok.com",
    "instagram.com",
    "twitch.tv",
    "reddit.com",
];

/// The URL's host, lower-cased, or `None` when the URL does not parse or has no host.
fn url_host(url: &str) -> Option<String> {
    url::Url::parse(url)
        .ok()?
        .host_str()
        .map(|h| h.trim_end_matches('.').to_ascii_lowercase())
}

/// True when `host` is `site` itself or a real subdomain of it, so `www.youtube.com`
/// matches `youtube.com` but `max.com`, `notyoutube.com` and `youtube.com.evil.example`
/// do not.
fn host_matches(host: &str, site: &str) -> bool {
    host == site
        || host
            .strip_suffix(site)
            .is_some_and(|rest| rest.ends_with('.'))
}

fn on_platform(host: Option<&str>, sites: &[&str]) -> bool {
    host.is_some_and(|h| sites.iter().any(|site| host_matches(h, site)))
}

pub async fn detect_engine(url: &str, mime_type: Option<&str>) -> Result<String> {
    let url_lower = url.to_lowercase();
    let mime = mime_type.unwrap_or("").to_lowercase();
    // Platform checks compare the parsed host only; an unparseable URL matches no
    // platform and falls through to the later steps.
    let host = url_host(url);

    // 1. MIME type takes priority over URL heuristics for direct binary types.
    //    The browser already sniffed the real Content-Type — trust it.
    if !mime.is_empty() {
        // Streaming manifests → yt-dlp
        if mime.contains("mpegurl") || mime.contains("dash+xml") || mime.contains("x-mpegurl") {
            return Ok("ytdlp".to_string());
        }
        // Generic binary/octet or known archive MIME → aria2c (fast direct download)
        if mime == "application/octet-stream"
            || mime.starts_with("application/zip")
            || mime.starts_with("application/x-rar")
            || mime.starts_with("application/x-7z")
            || mime.starts_with("application/pdf")
            || mime.starts_with("image/")
        {
            return Ok("aria2c".to_string());
        }
        // Direct audio/video with a real URL (not a platform page) → aria2c is faster
        if (mime.starts_with("video/") || mime.starts_with("audio/"))
            && !on_platform(host.as_deref(), &MEDIA_MIME_SITES)
        {
            return Ok("aria2c".to_string());
        }
        // text/html or application/xhtml → page URL, try yt-dlp
        if mime.contains("text/html") || mime.contains("xhtml") {
            return Ok("ytdlp".to_string());
        }
    }

    // 2. Direct binary file extensions should ALWAYS go to aria2c
    //    aria2c is faster and more reliable for raw files than yt-dlp's generic extractor.
    let direct_exts = [
        ".zip", ".rar", ".7z", ".tar.gz", ".iso", ".exe", ".msi", ".dmg", ".apk", ".bin", ".mp4",
        ".mkv", ".avi", ".mov", ".mp3", ".flac", ".wav", ".jpg", ".jpeg", ".png", ".gif", ".webp",
        ".bmp", ".svg", ".ico", ".doc", ".docx", ".pdf",
    ];
    for ext in direct_exts {
        if url_lower.split('?').next().unwrap_or("").ends_with(ext) {
            return Ok("aria2c".to_string());
        }
    }

    // 3. Known media platforms or stream manifests that strictly require yt-dlp
    if on_platform(host.as_deref(), &MEDIA_SITES) {
        return Ok("ytdlp".to_string());
    }

    if url_lower.contains(".m3u8") || url_lower.contains(".mpd") {
        return Ok("ytdlp".to_string());
    }

    // 4. If it looks like a generic webpage query (has ? or no extension), try yt-dlp
    //    Otherwise fallback to aria2c.
    let path = url_lower.split('?').next().unwrap_or(&url_lower);
    if !path.contains('.')
        || path.ends_with(".html")
        || path.ends_with(".htm")
        || path.ends_with(".php")
    {
        return Ok("ytdlp".to_string());
    }

    Ok("aria2c".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn engine(url: &str, mime: Option<&str>) -> String {
        detect_engine(url, mime).await.unwrap()
    }

    #[tokio::test]
    async fn platform_hosts_and_subdomains_go_to_ytdlp() {
        for url in [
            "https://youtube.com/watch?v=abc",
            "https://www.youtube.com/watch?v=abc",
            "https://m.youtube.com/watch?v=abc",
            "https://youtu.be/abc",
            "https://x.com/user/status/1",
            "https://WWW.Vimeo.COM/123",
        ] {
            assert_eq!(engine(url, None).await, "ytdlp", "{url}");
        }
    }

    #[tokio::test]
    async fn lookalike_hosts_and_path_mentions_are_not_platforms() {
        // #14: these used to match by substring and were misrouted to yt-dlp.
        for url in [
            "https://max.com/file",
            "https://notyoutube.com/v",
            "https://youtube.com.evil.example/v",
            "https://example.com/watch?v=youtube.com",
        ] {
            assert_eq!(engine(url, None).await, "aria2c", "{url}");
        }
    }

    #[tokio::test]
    async fn mime_manifest_wins_over_everything() {
        assert_eq!(
            engine(
                "https://cdn.example.com/a.mp4",
                Some("application/vnd.apple.mpegurl")
            )
            .await,
            "ytdlp"
        );
        assert_eq!(
            engine(
                "https://cdn.example.com/a.zip",
                Some("application/dash+xml")
            )
            .await,
            "ytdlp"
        );
    }

    #[tokio::test]
    async fn mime_binary_archive_and_image_go_to_aria2c() {
        for mime in [
            "application/octet-stream",
            "application/zip",
            "image/png",
            "application/pdf",
        ] {
            assert_eq!(
                engine("https://www.youtube.com/watch?v=abc", Some(mime)).await,
                "aria2c",
                "{mime}"
            );
        }
    }

    #[tokio::test]
    async fn direct_media_mime_checks_the_host() {
        assert_eq!(
            engine("https://cdn.example.com/v", Some("video/mp4")).await,
            "aria2c"
        );
        assert_eq!(
            engine("https://max.com/clip", Some("video/mp4")).await,
            "aria2c"
        );
        // a platform page served as video/* still needs yt-dlp
        assert_eq!(
            engine("https://www.youtube.com/watch?v=abc", Some("video/mp4")).await,
            "ytdlp"
        );
    }

    #[tokio::test]
    async fn direct_extension_beats_a_platform_host() {
        assert_eq!(
            engine("https://www.reddit.com/media/file.mp4", None).await,
            "aria2c"
        );
        assert_eq!(
            engine("https://example.com/setup.exe?x=1", None).await,
            "aria2c"
        );
    }

    #[tokio::test]
    async fn stream_manifests_go_to_ytdlp() {
        assert_eq!(
            engine("https://cdn.example.com/live/index.m3u8", None).await,
            "ytdlp"
        );
        assert_eq!(
            engine("https://cdn.example.com/stream.mpd?token=1", None).await,
            "ytdlp"
        );
    }

    #[tokio::test]
    async fn unparseable_urls_fall_through_without_error() {
        // no scheme: no host, so no platform match; the later steps decide
        assert_eq!(engine("youtube.com/watch", None).await, "aria2c");
        assert_eq!(engine("cdn/live/index.m3u8", None).await, "ytdlp");
        assert_eq!(engine("not a url.bin", None).await, "aria2c");
        assert!(detect_engine("", None).await.is_ok());
    }

    #[test]
    fn host_matches_needs_a_label_boundary() {
        assert!(host_matches("youtube.com", "youtube.com"));
        assert!(host_matches("m.youtube.com", "youtube.com"));
        assert!(!host_matches("notyoutube.com", "youtube.com"));
        assert!(!host_matches("max.com", "x.com"));
        assert!(!host_matches("youtube.com.evil.example", "youtube.com"));
    }
}
