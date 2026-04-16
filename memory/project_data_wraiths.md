---
name: Project Data Wraiths
description: 用户的网页抓精灵+桌宠单机游戏项目，位于 /Users/jojo/LcProjects/新项目
type: project
---

项目："数据幽灵"，浏览器访问不同网站时桌面弹出数据生物，玩家点击捕捉，抓到的精灵可放一只到桌面作为桌宠。

**Why:** 用户想做的纯 vibe coding 小游戏，非商业，个人玩票。
**How to apply:**
- 技术栈已定：Tauri 2.0 + WebExtension (MV3) + 本地 WebSocket (127.0.0.1:17345) + SQLite
- 平台：macOS 优先，跨平台预留
- 世界观：网络幽灵 / 数据生物路线
- 精灵素材：用户自己用 Claude Code 像素画插件画，MVP 只需要 2 只（bitling 比特灵、cachix 缓存兽）
- 捕捉机制：点击精灵 → 精灵球飞出 → 概率判定，成功入库
- 桌宠机制：全局快捷键 Cmd+Shift+P 调出仓库选一只，桌宠有 idle/walk 动作
- 设计文档全在 `docs/`，任务清单在 `docs/02_MVP任务清单.md`
- 扩展只读 hostname，不读 URL path/页面内容（隐私红线）
