# TASK-02 完成

## 实现内容

1. **WebSocket 服务器** (`src-tauri/src/ws_server.rs`)：
   - 监听 `127.0.0.1:17345`
   - 解析扩展发送的 JSON 消息（`hello`、`visit`）
   - 收到 `visit` 消息后，通过 `app_handle.emit("encounter:raw", payload)` 转发给前端
   - 向扩展发送确认消息（`ack`、`spawned`）

2. **前端事件监听** (`app/src/main.ts`)：
   - 使用 `@tauri-apps/api/event` 监听 `encounter:raw` 事件
   - 在控制台打印接收到的 hostname

3. **依赖添加** (`src-tauri/Cargo.toml`)：
   - `tokio-tungstenite = "0.21"`（WebSocket 实现）
   - `tokio = { version = "1", features = ["net", "sync", "rt"] }`
   - `futures = "0.3"`（StreamExt、SinkExt traits）

4. **集成** (`src-tauri/src/lib.rs`)：
   - 在 Tauri `setup` 钩子中启动 WebSocket 服务器异步任务

## 测试结果

- Rust 代码编译通过：`cargo check` 无错误
- 前端 TypeScript 类型检查通过

## 手动测试步骤

1. 启动应用：`pnpm tauri dev`
2. 使用 `websocat` 发送测试消息：
   ```bash
   echo '{"type":"visit","hostname":"example.com"}' | websocat ws://127.0.0.1:17345
   ```
3. 查看应用控制台输出，应出现：
   ```
   Received encounter:raw event: {hostname: "example.com", ts: ...}
   Hostname from extension: example.com
   ```

## 已知问题

- 暂无（等待实际连接测试）

## 请求 Opus 审核