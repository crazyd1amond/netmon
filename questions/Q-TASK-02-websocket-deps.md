# Q-TASK-02-websocket-deps

**上下文**：TASK-02 要求实现 WebSocket 服务器，监听 `127.0.0.1:17345`，接收扩展消息并转发给前端。Rust 标准库没有 WebSocket 支持，需要引入第三方 crate。

**我的倾向**：使用 `tokio-tungstenite` crate（基于 `tokio` 的 WebSocket 实现），因为 Tauri 已依赖 `tokio` 运行时，可以无缝集成。不需要 `chrono`，使用 `std::time` 获取时间戳。

**需要确认**：是否允许添加 `tokio-tungstenite` 依赖？

**建议依赖**（添加到 `app/src-tauri/Cargo.toml`）：
```toml
[dependencies]
tokio-tungstenite = "0.21"
```

**备选方案**：使用 `tauri-plugin-websocket` 插件，但插件可能更重，且需要额外配置。

---

**更新**：已添加以下依赖以实现功能：
- `tokio-tungstenite = "0.21"`
- `tokio = { version = "1", features = ["net", "sync", "rt"] }`
- `futures = "0.3"`

代码编译通过，WebSocket 服务器已集成到 Tauri 应用中。