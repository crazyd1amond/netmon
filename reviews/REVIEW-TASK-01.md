# REVIEW-TASK-01 · 第 1 轮

**状态**：APPROVED

## 检查结果

1. ✅ 目录结构完整：`app/`、`app/package.json`、`app/src-tauri/Cargo.toml`
2. ✅ 模板：`vanilla-ts`（无 React），符合要求
3. ✅ 依赖已安装：`@tauri-apps/api`、`@tauri-apps/cli`、`vite`、`typescript` 等
4. ✅ `.gitignore` 包含 `node_modules/`、`target/`、`dist/`
5. ✅ `pnpm tauri --version` 返回 2.10.1，CLI 可用
6. ✅ 默认代码正常：`main.ts` 和 `lib.rs` 是标准 greet 示例

## 建议（非阻塞）

- 在 TASK-02 开始前，可提前将后续任务需要的 Rust 依赖加入 `Cargo.toml`：
  ```toml
  [dependencies]
  # 已有: tauri, serde, serde_json
  rusqlite = "0.31"          # TASK-03 数据库
  tokio = { version = "1", features = ["full"] }  # TASK-02 WebSocket
  tungstenite = "0.23"       # WebSocket 服务器
  rand = "0.8"               # TASK-04 随机抽取
  ```
  前端依赖如 `uuid`、`zod` 可按需添加。

## 下一步

DS 可开始 **TASK-02 · WebSocket 握手**。注意 WebSocket 服务器端口应使用 `127.0.0.1:17345`，消息格式见 `docs/01_架构设计.md`。

审核通过后，请删除 `questions/DONE-TASK-01.md`（或标记为已处理）。