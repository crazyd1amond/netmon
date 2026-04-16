use std::path::{Path, PathBuf};
use std::process::Command;

const STATE_FILE: &str = "proxy_state.json";

pub fn detect_network_service() -> Option<String> {
    let output = Command::new("networksetup")
        .arg("-listallnetworkservices")
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines().skip(1) {
        let line = line.trim();
        if line.starts_with('*') || line.is_empty() {
            continue;
        }
        if line == "Wi-Fi" || line == "Ethernet" || line == "USB 10/100/1000 LAN" {
            if has_ip(line) {
                return Some(line.to_string());
            }
        }
    }
    for line in text.lines().skip(1) {
        let line = line.trim();
        if line.starts_with('*') || line.is_empty() {
            continue;
        }
        if has_ip(line) {
            return Some(line.to_string());
        }
    }
    None
}

fn has_ip(service: &str) -> bool {
    let output = Command::new("networksetup")
        .args(["-getinfo", service])
        .output();
    match output {
        Ok(o) => {
            let text = String::from_utf8_lossy(&o.stdout);
            text.lines().any(|l| {
                l.starts_with("IP address:") && !l.contains("none")
            })
        }
        Err(_) => false,
    }
}

pub fn enable_system_proxy(service: &str, port: u16) -> Result<(), String> {
    let port_str = port.to_string();
    let commands = [
        vec!["-setwebproxy", service, "127.0.0.1", &port_str],
        vec!["-setsecurewebproxy", service, "127.0.0.1", &port_str],
        vec!["-setwebproxystate", service, "on"],
        vec!["-setsecurewebproxystate", service, "on"],
    ];
    for args in &commands {
        let status = Command::new("networksetup")
            .args(args)
            .status()
            .map_err(|e| format!("networksetup failed: {}", e))?;
        if !status.success() {
            return Err(format!("networksetup {:?} failed with {}", args, status));
        }
    }
    println!("[proxy] System proxy enabled on {} → 127.0.0.1:{}", service, port);
    Ok(())
}

pub fn disable_system_proxy(service: &str) -> Result<(), String> {
    let commands = [
        vec!["-setwebproxystate", service, "off"],
        vec!["-setsecurewebproxystate", service, "off"],
    ];
    for args in &commands {
        let _ = Command::new("networksetup")
            .args(args)
            .status();
    }
    println!("[proxy] System proxy disabled on {}", service);
    Ok(())
}

fn state_file_path(data_dir: &Path) -> PathBuf {
    data_dir.join(STATE_FILE)
}

pub fn save_proxy_state(data_dir: &Path, service: &str) -> Result<(), String> {
    let content = serde_json::json!({ "service": service });
    std::fs::write(state_file_path(data_dir), content.to_string())
        .map_err(|e| format!("Failed to save proxy state: {}", e))
}

pub fn remove_state_file(data_dir: &Path) {
    let _ = std::fs::remove_file(state_file_path(data_dir));
}

pub fn cleanup_stale_proxy(data_dir: &Path) {
    let path = state_file_path(data_dir);
    if !path.exists() {
        return;
    }
    println!("[proxy] Found stale proxy state, cleaning up...");
    if let Ok(content) = std::fs::read_to_string(&path) {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(service) = json["service"].as_str() {
                let _ = disable_system_proxy(service);
            }
        }
    }
    let _ = std::fs::remove_file(&path);
    println!("[proxy] Stale proxy cleaned up");
}
