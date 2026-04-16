use std::collections::HashMap;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tauri::AppHandle;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

type BoxError = Box<dyn std::error::Error + Send + Sync>;

const PROXY_PORT: u16 = 17346;
const DEDUP_SECONDS: u64 = 5;

const IGNORED_SUFFIXES: &[&str] = &[
    "apple.com", "icloud.com", "mzstatic.com", "apple-dns.net",
    "googleapis.com", "gstatic.com", "google.com", "googleusercontent.com",
    "googlevideo.com", "google-analytics.com", "googletagmanager.com",
    "doubleclick.net", "googlesyndication.com", "googleadservices.com",
    "cloudflare.com", "cloudflare-dns.com", "cloudflareinsights.com",
    "akamaized.net", "akamai.net", "akamaihd.net",
    "fastly.net", "fastlylb.net",
    "cloudfront.net", "amazonaws.com",
    "digicert.com", "letsencrypt.org",
    "mozilla.net", "mozilla.org", "firefox.com",
    "microsoft.com", "msecnd.net", "msftconnecttest.com",
    "hdslb.com", "bilivideo.com", "bilivideo.cn", "biliapi.net",
    "mchost.guru", "mountaintoys.cn", "tanx.com",
    "byteimg.com", "bytedance.com", "bytedance.net", "bytecdn.cn",
    "snssdk.com", "pstatp.com", "toutiao.com",
    "alicdn.com", "aliyun.com", "aliyuncs.com", "tbcdn.cn",
    "ksyun.com", "kssws.ks-cdn.com",
    "sentry.io", "segment.io", "mixpanel.com",
    "icloud.com.cn", "apple.com.cn",
    "localhost",
];

fn extract_base_domain(host: &str) -> String {
    let parts: Vec<&str> = host.split('.').collect();
    if parts.len() <= 2 {
        return host.to_string();
    }
    // For most domains, take last 2 parts (e.g., bilibili.com)
    // For co.xx / com.xx TLDs, take last 3
    let len = parts.len();
    let sld = parts[len - 2];
    if matches!(sld, "co" | "com" | "org" | "net" | "gov" | "edu" | "ac") && len >= 3 {
        parts[len - 3..].join(".")
    } else {
        parts[len - 2..].join(".")
    }
}

fn should_process_hostname(host: &str) -> bool {
    if host.parse::<std::net::IpAddr>().is_ok() {
        return false;
    }
    let base = extract_base_domain(host);
    !IGNORED_SUFFIXES.iter().any(|suffix| {
        base == *suffix || base.ends_with(&format!(".{}", suffix))
    })
}

pub async fn start_proxy_server(app_handle: AppHandle) -> Result<(), BoxError> {
    let listener = TcpListener::bind(format!("127.0.0.1:{}", PROXY_PORT)).await?;
    println!("[proxy] HTTP proxy listening on 127.0.0.1:{}", PROXY_PORT);

    let (tx, rx) = mpsc::unbounded_channel::<String>();

    tokio::spawn(hostname_consumer(rx, app_handle));

    loop {
        match listener.accept().await {
            Ok((stream, _)) => {
                let tx = tx.clone();
                tokio::spawn(async move {
                    if let Err(e) = handle_client(stream, tx).await {
                        let msg = e.to_string();
                        if !msg.contains("Connection reset")
                            && !msg.contains("Broken pipe")
                            && !msg.contains("unexpected eof")
                            && !msg.contains("timed out")
                            && !msg.contains("Connection refused")
                            && !msg.contains("nodename nor servname")
                        {
                            eprintln!("[proxy] client error: {}", msg);
                        }
                    }
                });
            }
            Err(e) => {
                eprintln!("[proxy] accept error: {}", e);
            }
        }
    }
}

async fn handle_client(
    stream: TcpStream,
    hostname_tx: mpsc::UnboundedSender<String>,
) -> Result<(), BoxError> {
    let mut reader = BufReader::new(stream);
    let mut first_line = String::new();
    reader.read_line(&mut first_line).await?;

    if first_line.is_empty() {
        return Ok(());
    }

    let parts: Vec<&str> = first_line.trim().splitn(3, ' ').collect();
    if parts.len() < 2 {
        return Ok(());
    }

    let method = parts[0].to_uppercase();

    if method == "CONNECT" {
        handle_connect(reader, parts[1], hostname_tx).await
    } else {
        handle_plain_http(reader, &first_line, parts[1], hostname_tx).await
    }
}

async fn handle_connect(
    mut reader: BufReader<TcpStream>,
    target: &str,
    hostname_tx: mpsc::UnboundedSender<String>,
) -> Result<(), BoxError> {
    // Read and discard remaining headers
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).await?;
        if line == "\r\n" || line == "\n" || line.is_empty() {
            break;
        }
    }

    let hostname = target.split(':').next().unwrap_or(target).to_string();

    // Connect to the target
    let remote = TcpStream::connect(target).await?;

    // Send 200 Connection Established
    let mut client = reader.into_inner();
    client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n").await?;

    if should_process_hostname(&hostname) {
        let _ = hostname_tx.send(extract_base_domain(&hostname));
    }

    let (mut client_read, mut client_write) = tokio::io::split(client);
    let (mut remote_read, mut remote_write) = tokio::io::split(remote);

    let c2r = tokio::io::copy(&mut client_read, &mut remote_write);
    let r2c = tokio::io::copy(&mut remote_read, &mut client_write);

    tokio::select! {
        _ = c2r => {}
        _ = r2c => {}
    }

    Ok(())
}

async fn handle_plain_http(
    mut reader: BufReader<TcpStream>,
    first_line: &str,
    url: &str,
    hostname_tx: mpsc::UnboundedSender<String>,
) -> Result<(), BoxError> {
    // Read all headers
    let mut headers = first_line.to_string();
    let mut host_header = String::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).await?;
        headers.push_str(&line);
        if line.starts_with("Host:") || line.starts_with("host:") {
            host_header = line.trim().trim_start_matches("Host:").trim_start_matches("host:").trim().to_string();
        }
        if line == "\r\n" || line == "\n" || line.is_empty() {
            break;
        }
    }

    // Extract hostname from Host header or URL
    let hostname = if !host_header.is_empty() {
        host_header.split(':').next().unwrap_or(&host_header).to_string()
    } else if url.starts_with("http://") || url.starts_with("https://") {
        url.split("://").nth(1)
            .and_then(|s| s.split('/').next())
            .and_then(|s| s.split(':').next())
            .unwrap_or("")
            .to_string()
    } else {
        return Ok(());
    };

    if hostname.is_empty() {
        return Ok(());
    }

    // Determine target
    let port = if host_header.contains(':') {
        host_header.split(':').nth(1).and_then(|p| p.parse().ok()).unwrap_or(80u16)
    } else {
        80u16
    };

    let target = format!("{}:{}", hostname, port);
    let mut remote = TcpStream::connect(&target).await?;

    // Forward the request we already read
    remote.write_all(headers.as_bytes()).await?;

    // Send hostname for processing
    if should_process_hostname(&hostname) {
        let _ = hostname_tx.send(hostname);
    }

    // Bidirectional copy for remaining data
    let mut client = reader.into_inner();
    tokio::io::copy_bidirectional(&mut client, &mut remote).await?;

    Ok(())
}

async fn hostname_consumer(
    mut rx: mpsc::UnboundedReceiver<String>,
    app_handle: AppHandle,
) {
    let mut seen: HashMap<String, Instant> = HashMap::new();

    while let Some(hostname) = rx.recv().await {
        let now = Instant::now();

        // Prune old entries periodically
        if seen.len() > 1000 {
            seen.retain(|_, t| now.duration_since(*t).as_secs() < 60);
        }

        // Short-term dedup
        if let Some(last) = seen.get(&hostname) {
            if now.duration_since(*last).as_secs() < DEDUP_SECONDS {
                continue;
            }
        }
        seen.insert(hostname.clone(), now);

        println!("[proxy] captured hostname: {}", hostname);

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;

        if let Err(e) = crate::visit::process_visit(&hostname, timestamp, &app_handle).await {
            eprintln!("[proxy] visit processing error: {}", e);
        }
    }
}
