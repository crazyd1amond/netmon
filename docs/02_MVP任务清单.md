# 02 · MVP 任务清单（给 DS 的实现路线图）

按顺序执行。**每完成一个 TASK，DS 在 `questions/` 留言或等用户触发 Opus 审核，审核通过后再进入下一个 TASK**。

---

## TASK-01 · 脚手架

**目标**：跑起一个空 Tauri + Vite + TS 项目，`pnpm tauri dev` 能打开一个空白窗口。

**交付**：
- `app/` 目录，`pnpm create tauri-app` 初始化，模板选 TypeScript + Vite + Vanilla 或 Svelte（DS 自己定，别选 React 以减少依赖）
- `app/package.json` 能跑 `pnpm tauri dev`
- `.gitignore`（node_modules / target / dist）

**验收**：跑起来能看到窗口。

---

## TASK-02 · WebSocket 握手

**目标**：Rust 起本地 WS server，前端能收到消息。

**交付**：
- `src-tauri/src/ws_server.rs`：监听 `127.0.0.1:17345`，接受 JSON 消息
- 收到 `{type:"visit", hostname:"xxx"}` 后，通过 `app_handle.emit("encounter:raw", payload)` 转发给前端
- 前端在主窗口挂一个监听，console.log 收到的 hostname
- 用 `websocat` 或 `wscat` 手动连上测试：`echo '{"type":"visit","hostname":"test.com"}' | websocat ws://127.0.0.1:17345`

**验收**：手动发消息，前端 console 打印 hostname。

---

## TASK-03 · SQLite 初始化 + species 静态数据

**目标**：程序启动时初始化 SQLite，导入静态精灵数据。

**交付**：
- `src-tauri/src/db.rs`：用 `rusqlite`，schema 见 `docs/01_架构设计.md`
- `src-tauri/resources/species.json`：预置 2 只精灵（见 `docs/03_精灵素材规范.md`）
- 启动时如 species 表为空，从 JSON 导入
- 暴露 Tauri command `get_all_species()` 给前端
- **精灵像素绘制**：用 Aseprite MCP 插件画两只精灵的 8 帧图（idle×4 + walk×4），放在 `assets/sprites/bitling/` 和 `assets/sprites/cachix/` 目录下（详见 `docs/03_精灵素材规范.md`）。如时间不够，可用纯色占位图，但至少画完一只精灵的 idle 帧以验证流程。

**验收**：
1. 前端调用 `invoke('get_all_species')` 拿到 2 条记录
2. 检查 `assets/sprites/bitling/idle_01.png` 存在（占位图亦可）

---

## TASK-04 · 栖息地 + 遭遇逻辑（纯逻辑，最容易测）

**目标**：把 "hostname → 是否出精灵 → 出哪只" 做成纯函数。

**交付**：
- `src-tauri/src/habitat.rs`：
  - `fn hostname_category(host: &str) -> Category`：根据 TLD / 关键词分类
  - `fn hostname_to_pool(host: &str, all_species: &[Species]) -> Vec<String>`：确定性 hash，选 3 只
- `src-tauri/src/encounter.rs`：
  - `fn should_spawn(host: &str, last_ts: Option<i64>, now: i64) -> bool`：冷却判断，默认 10 分钟
  - `fn roll_encounter(pool: &[Species]) -> Species`：按稀有度权重抽一只
  - `fn roll_catch(rarity: Rarity) -> bool`：按捕获率判定
- **单元测试**：每个函数至少 3 个用例，覆盖边界
- 把 `visit` 消息接进来：收到 hostname → 查冷却 → should_spawn → roll_encounter → emit `encounter:new`

**验收**：
- `cargo test` 全绿
- 手动发 visit 消息，前端收到 `encounter:new` 事件

---

## TASK-05 · 遭遇窗口 + 捕捉交互

**目标**：前端能在屏幕上弹出透明精灵窗口，玩家可点击抓捕。

**交付**：
- 新建窗口类型 `encounter`，透明 / 无边框 / 置顶 / 无任务栏 / 无阴影
- 收到 `encounter:new` 事件 → 在屏幕随机位置创建该窗口（或复用单例）
- 窗口内容：一个精灵 idle 动画（4 帧循环）。动画从 `assets/sprites/<species_id>/idle_*.png` 加载；如果文件缺失，显示一个纯色方块占位。
- 鼠标点击触发：
  1. 鼠标位置射出一个精灵球 DOM 元素，CSS animation 飞向精灵
  2. 命中后摇 3 次
  3. 调 `invoke('attempt_catch', ...)` 拿结果
  4. 成功：播放淡出 + 入库
  5. 失败：精灵挣脱，窗口淡出
- 10 秒内不点击 → 精灵逃跑（窗口淡出）

**验收**：走完完整抓捕流程，成功时数据库 `sprite_instances` 多一条记录。

---

## TASK-06 · 仓库窗口 + 全局快捷键 + 桌宠

**目标**：打通最后一环。

**交付**：
- 全局快捷键 `Cmd+Shift+P` 打开/关闭仓库窗口（普通窗口即可）
- 仓库窗口列出所有 `sprite_instances`，每条带"设为桌宠"按钮
- 点击后调 `invoke('set_companion', ...)`
- 桌宠窗口（透明置顶）显示当前 companion，idle 循环 + 偶尔 walk 几步。动画从 `assets/sprites/<species_id>/` 加载对应帧；缺失时用占位图。
- walk 简单实现：每 10-20 秒移动窗口 100px 左右，用 Tauri 的 `set_position`

**验收**：
1. 抓到一只精灵
2. 按 `Cmd+Shift+P` 打开仓库
3. 点"设为桌宠"
4. 桌宠出现在桌面，能看到 idle，偶尔走几步
5. 再按 `Cmd+Shift+P` 关闭仓库

---

## 任务完成流程

每完成一个 TASK，DS 按以下步骤：

1. 在 `questions/DONE-TASK-XX.md` 写一行：`Task XX 完成，请求审核。` + 简述实现要点
2. 等 Opus 在 `reviews/REVIEW-TASK-XX.md` 写审核结果
3. 如果 PASS → 进下一个
4. 如果 CHANGES_REQUESTED → 按意见修改，再次提交
