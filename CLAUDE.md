# 项目规约（给未来的 Claude 看）

## 项目信息
- **名称**：数据幽灵 (Data Wraiths) —— "抓精灵 + 桌宠" 单机游戏
- **工作目录**：`/Users/jojo/LcProjects/新项目/`
- **技术栈**：Tauri 2 + Vite + TypeScript（前端）/ Rust + rusqlite + tokio-tungstenite（后端）
- **完整架构与任务路线**：见 `docs/01_架构设计.md`、`docs/02_MVP任务清单.md`
- **项目进展**：见 `项目状态报告.md`

## 协作模式
- **单模型独立开发**。历史上曾用 Opus(审核) + DeepSeek(实现) 分工，`reviews/` 与 `questions/` 目录为历史存档，**不再新增内容**。
- 不需要走"交付 → 审核 → 进入下一任务"流程，直接按 TODO.md 推进。

## TODO.md 规则（**重要**）
- **任何"先简化、以后再改"的决定、临时方案、硬编码、占位、已知但未修的警告，必须立即写进 `TODO.md`**。不得口头交代就略过。
- 条目格式：`- [ ] [类别] 简述 — **动因**：为什么先这么做；**触发**：什么时候应该回头处理。`
- 完成一条改为 `- [x]`，**保留条目不删**，便于回溯决策链。
- 每次开始新 TASK 前先扫一遍 TODO.md，看是否有与本次变更相关的历史决策要一起处理。

## 代码约束
- Tauri 用 **2.x** API（`tauri::Manager`、`app.path().app_local_data_dir()` 等），不要用 Tauri 1 的 `tauri::api::path::*`。
- 跨 `await` 传递的 `Box<dyn Error>` 必须是 `Send + Sync`。
- 改完 Rust 代码后跑 `cargo check` 和 `cargo test`，两者都绿才算完成。
- 前端改动后看 DevTools console 有没有红字。

## 手动测试习惯
- 每个 TASK 完成后，给出一个"手动测试脚本"让用户跑一遍（多终端步骤 + 预期输出 + 失败自救表），不能只靠单元测试宣称完成。

## 目录约定
```
docs/       # 设计文档（稳定规范，不轻易改）
app/        # Tauri 主程序
  src/      # 前端 TS
  src-tauri/
    src/    # Rust 后端
    resources/  # 编译期嵌入的静态资源（如 species.json）
assets/     # 原始素材（设计时参考，前端实际使用时按需复制到 app/src/assets/）
TODO.md     # 延迟决策与待办（**见上方规则**）
项目状态报告.md  # 当前进展快照
```
