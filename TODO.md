# TODO · 延迟决策与待办清单

> 所有在实现中被"先简化、以后再改"的决定、临时方案、已知但未修的问题都记在这里。
> 新增条目格式：`- [ ] [类别] 简述 — **动因**：为什么先这么做；**触发**：什么时候应该回头处理。`
> 完成后改为 `- [x]`，保留条目不要删。

## 架构与设计

- [ ] [资源加载] 精灵 PNG 目前走 **方案 A**（复制到 `app/src/assets/` 由 Vite 打包进 bundle）。
  - **动因**：MVP 阶段素材少、路径问题越少越好。
  - **触发**：素材数量超过 ~50 张，或需要支持玩家自定义/热更新素材时，升级到 **方案 B**（Tauri `convertFileSrc` + `assetProtocol` 白名单），改动面仅为 `<img src>` 写法，核心逻辑不变。

- [ ] [数据库] `rusqlite::Connection` 用 `Arc<Mutex<Connection>>` 管理。
  - **动因**：Tauri 单进程够用，写入量小。
  - **触发**：如果出现长时间持锁（>50ms）或多并发写入竞争，换成连接池（`r2d2_sqlite`）或把 DB 访问收敛到单独的 actor 任务。

- [ ] [遭遇冷却] `COOLDOWN_SECONDS = 10 * 60` 硬编码在 `encounter.rs`。
  - **动因**：MVP 不做配置系统。
  - **触发**：做设置面板时移到用户配置。

- [ ] [栖息地池] `hostname_to_pool` 现在对所有 host 一视同仁，没用到 `hostname_category`。
  - **动因**：分类函数写好了但 MVP 不接入，避免"社交网站只出社交精灵"这种强耦合限制测试数据。
  - **触发**：精灵种类 ≥10 且想做主题化栖息地时接入。

- [ ] [窗口透明] 遭遇窗口目前用 `transparent: false` + 深色背景，非真正透明浮窗。
  - **动因**：macOS 下 Tauri 2 的 `transparent: true` + `macos-private-api` 存在首帧全透明不渲染的问题。调试确认 show() 成功但用户看不到。
  - **触发**：研究 macOS WKWebView 透明窗口的正确姿势（可能需要在 show() 前预渲染一帧），或等 Tauri 上游修复。改动面：tauri.conf.json + encounter.css。

- [x] [全屏置顶] `alwaysOnTop` 在 macOS 全屏 Space 中无效（仅桌面 Space 生效）。
  - **动因**：macOS 系统级限制，全屏 app 在独立 Space，alwaysOnTop 只在同 Space 内生效。
  - **解决**：TASK-V2-01 用 NSPanel + `NonactivatingPanel` styleMask + `CanJoinAllSpaces | FullScreenAuxiliary` collectionBehavior 实现。在 `native_overlay.rs` 中把 Tauri 的 NSWindow 的 contentView 移入新建的 NSPanel，hide 原窗口。

- [x] [系统托盘] 主窗口已隐藏，但目前没有托盘图标。用户无法从 UI 退出或打开仓库。
  - **动因**：MVP 先跑通遭遇/捕捉/桌宠链路，托盘非关键路径。dev 模式可 Ctrl+C 退出。
  - **解决**：TASK-V2-02 用 Tauri 的 `tray` API 实现。托盘菜单（打开仓库 / 退出），左键点击切换窗口，退出时清理系统代理。

## 素材与占位

- [ ] [素材] 目前仅 `bitling/idle_01.png` 一帧是"像样的"，其余为纯色占位。
  - **动因**：验证流程优先。
  - **触发**：TASK-05 / TASK-06 功能做完后补完 `idle_01-04` + `walk_01-04` × 2 只精灵共 16 张。

- [ ] [素材] 只有 2 只精灵（bitling / cachix）。
  - **动因**：MVP 验证够用。
  - **触发**：MVP 打通后扩充到 6~8 只，覆盖 common/rare/epic/legendary 各档，便于测试抽卡分布。

## 已知但未修的警告

- [ ] [warnings] `habitat::hostname_category`、`encounter::catch_rate`、`roll_catch`、`current_timestamp` 有 dead_code 告警。
  - **动因**：`catch_rate`/`roll_catch` 会在 TASK-05 `attempt_catch` 中用到；`hostname_category` 见上条；`current_timestamp` 可能删。
  - **触发**：TASK-05 接入捕捉后重新检视，还没用到的就删。

- [x] [代理] 强制杀进程时系统代理未恢复，导致断网。
  - **动因**：`RunEvent::Exit` 回调在 kill -9 时不触发。crash recovery 在下次启动时清理，但如果用户不重启 Netmon 就会一直断网。
  - **解决**：添加 ctrlc signal handler 处理 SIGINT/SIGTERM，kill -9 仍靠 crash recovery。

- [x] [遭遇定位] 遭遇窗口应出现在浏览器窗口之上，目前在光标附近但可能在不同 Space。
  - **动因**：macOS 全屏 Space 限制，alwaysOnTop 只在同 Space 生效。cursor position 定位已实现但如果用户在全屏浏览器中仍可能看不到。
  - **解决**：TASK-V2-01 NSPanel 方案解决。

- [ ] [代理噪声] `Operation timed out` 错误日志过多，应静默处理。
  - **动因**：部分目标服务器连接慢，不影响功能但日志刷屏。
  - **触发**：在 proxy_server.rs 的错误过滤中加入 `"Operation timed out"` 和 `"Connection refused"`。

- [ ] [浏览器扩展] `extension/` 目录保留作为可选替代方案，未集成到主流程。
  - **动因**：已改用系统代理方案，扩展不再是必需。
  - **触发**：如果系统代理方案在某些平台不可用，可作为回退。

## 任务进度

### MVP (v1.0) — 全部完成
- [x] TASK-01 ~ TASK-04 · 脚手架、WebSocket、SQLite、遭遇逻辑
- [x] TASK-05 · 遭遇窗口 + 捕捉交互
- [x] TASK-06 · 仓库窗口 + 全局快捷键 + 桌宠
- [x] TASK-07 · 本地代理捕获域名（替代浏览器扩展）

### v2.0
- [x] TASK-V2-01 · NSPanel 全屏���盖
- [x] TASK-V2-02 · 系统托盘
- [ ] TASK-V2-03 · 扩充精灵
- [ ] TASK-V2-04 · 打包 + 端到端测试

## v2.0 新增延迟决策

- [ ] [桌宠拖拽] 拖拽用 JS `mousemove` 全局监听 + `overlay_set_position`，不是 macOS 原生 `startDragging`。
  - **动因**：NSPanel 的原 NSWindow 已被 `orderOut` 隐藏，Tauri 的 `startDragging()` 不再作用于可见面板。JS 方案简单够用。
  - **触发**：如果快速拖拽时鼠标跑出面板导致丢失追踪，或需要跨屏拖拽，改用 Rust 层 `NSEvent.addGlobalMonitorForEvents` 实现全局鼠标追踪。

- [ ] [坐标换算] `overlay_set_position` 约定使用 **屏幕点**（logical points），JS 需手动除以 `scaleFactor` 把 `monitor.size`、`get_cursor_position` 从物理像素转为点。
  - **动因**：NSPoint 原生就是点，JS 转换成本低，Rust 侧无需拿 `backingScaleFactor`。
  - **触发**：未来加多显示器支持时需重新梳理（不同显示器可能不同 DPI）。

- [ ] [多显示器] 当前仅支持单屏。`setFrameOrigin` 使用全局屏幕坐标，但 JS 侧用 `currentMonitor()` 计算位置，多屏可能有偏差。
  - **动因**：MVP 单屏就够。
  - **触发**：用户反馈多屏位置不对时处理。
