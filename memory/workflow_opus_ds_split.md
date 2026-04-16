---
name: Workflow Opus-DS Split
description: 用户在新项目采用 Opus 做规划/审核、DeepSeek 写代码、用户做中介的协作模式
type: feedback
---

在"数据幽灵"项目里，用户同时开两个 Claude Code 终端：一个跑 Opus 4.6（规划/设计/审核），一个跑 DeepSeek（写代码/测试）。两个 agent 不直接通信，用户负责传话。

**Why:** 用户想利用 Opus 的设计能力和 DS 的廉价代码产出，自己做 orchestrator。
**How to apply:**
- 所有 Opus ↔ DS 通信走仓库文件，不靠对话：
  - `docs/` — Opus 写的稳定规范，DS 只读不改
  - `reviews/REVIEW-TASK-XX.md` — Opus 写的审核意见
  - `questions/Q-*.md` — DS 提的问题（阻塞）
  - `questions/DONE-TASK-XX.md` — DS 完成后请求审核
- Opus 这一侧：不写实现代码，只写规范和 review。拿到用户的"请审核 TASK-XX"时，去读 DS 写的代码和 `questions/DONE-TASK-XX.md`，写 review 到 `reviews/`
- 审核状态用三档：APPROVED / CHANGES_REQUESTED / BLOCKED
- 任务按 `docs/02_MVP任务清单.md` 里的 TASK-01 到 TASK-06 顺序执行
