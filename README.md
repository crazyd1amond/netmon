# 数据幽灵 (Data Wraiths) — 项目总览

一款"抓精灵 + 桌宠"混合单机游戏。玩家在浏览不同网站时，会有"数据生物"从屏幕中浮现，可以捕捉；抓到的精灵可放一只到桌面作为桌宠陪伴。

- 技术栈：Tauri 2.0 (Rust + WebView) + WebExtension (MV3) + 本地 WebSocket + SQLite
- 平台：macOS 优先，跨平台预留
- 世界观：网络幽灵 / 数据生物

## 仓库结构

```
docs/        # Opus 写的设计文档（稳定规范）
reviews/     # Opus 对 DS 提交代码的审核意见
questions/   # DS 在实现过程中提的问题，Opus 回答
assets/      # 美术资源（像素精灵素材）
app/         # Tauri 桌面主程序
extension/   # 浏览器扩展
```

## 角色分工

- **Opus 4.6**（另一终端窗口）：规划、设计、审核
- **DeepSeek**（另一终端窗口）：实现代码和测试
- **用户**：中介，在两个终端间传递进度

详见 `docs/04_协作流程.md`。
