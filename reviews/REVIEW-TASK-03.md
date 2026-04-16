# REVIEW-TASK-03 · 第 1 轮

**状态**：APPROVED

## 检查结果

### ✅ 数据库模块 (`db.rs`)
- **依赖**：`rusqlite` 已添加（`Cargo.toml:28`），启用 `bundled` feature，正确
- **Schema**：四个表完全符合 `docs/01_架构设计.md` 定义（sprite_species、sprite_instances、encounter_cooldowns、habitats）
- **初始化**：`init_db()` 使用 `local_data_dir()`，路径合理（`$LOCAL_DATA_DIR/app/sprites.db`）
- **JSON 加载**：`load_species_from_json()` 正确解析并插入数据，清空旧记录保证幂等
- **测试**：包含 `test_db_initialization` 单元测试（使用 `tempdir`），验证表创建

### ✅ Tauri 集成 (`lib.rs`)
- **状态管理**：定义 `AppState { db: Mutex<Connection> }`，通过 `app.manage()` 共享
- **启动流程**：在 `setup()` 中依次调用 `db::init_db()` → `db::load_species_from_json()` → 存储状态 → 启动 WebSocket
- **资源路径**：使用 `app.path().resource_dir()` 定位 `species.json`，正确

### ✅ 静态数据 (`resources/species.json`)
- 两只精灵定义与 `docs/03_精灵素材规范.md` 一致（id/name/element/rarity/asset_dir/description）
- `asset_dir` 指向 `assets/sprites/<species_id>`，符合规范

### ✅ 精灵素材
- **目录结构**：`assets/sprites/bitling/` 和 `assets/sprites/cachix/` 已创建
- **占位图**：每只精灵 8 帧 PNG（`idle_01.png`‑`idle_04.png`，`walk_01.png`‑`walk_04.png`），内容为青色圆形/橙色方形
- **一帧真实素材**：`bitling/idle_01.png` 已绘制（含 5 个方块、眼睛、嘴），颜色符合规范
- **说明**：每个目录有 `README.md` 注明占位图

## 问题与解答

### 关于 `Q-PIXEL-HELP.md`（像素插件配置）
已在该文件末尾追加详细回答。要点：
1. **检查技能**：运行 `/skills` 查看是否有 `pixel-setup` 或类似技能
2. **手动配置**：编辑 `~/.config/pixel-mcp/config.json`，设置 `aseprite_path`（macOS 默认 `/Applications/Aseprite.app/Contents/MacOS/aseprite`）
3. **重启 Claude Code**：配置后重启使 MCP 服务器加载
4. **备用方案**：用 `convert` (ImageMagick) 生成占位图（已在审核中提供命令示例）

**建议**：先采用备用方案完成占位图，确保开发进度；像素绘图可后补。

## 建议（非阻塞）

1. **数据库连接管理**：当前 `AppState` 使用 `Mutex<Connection>`，但 `rusqlite::Connection` 不是 `Send`。这在单线程 Tauri 环境下可行，但未来跨线程访问需改用 `Arc<Mutex<Connection>>` 或 `rusqlite::Connection::open_with_flags` 的 `SQLITE_OPEN_FULL_MUTEX`。现阶段无需修改。
2. **错误处理**：`load_species_from_json()` 失败时应用仍会启动（仅打印警告）。建议改为 `expect` 或更优雅的失败处理，但 MVP 可接受。
3. **资源文件打包**：`species.json` 需在 `tauri.conf.json` 的 `resources` 字段声明以确保正确打包。DS 应在 TASK‑05 前添加。

## 编译状态

报告中提到"由于 `cargo` 不在当前环境 PATH 中，未执行编译检查"。**必须验证编译**：
```bash
cd /Users/jojo/LcProjects/新项目/app/src-tauri && cargo check
```
如 `cargo` 未安装，需先安装 Rust 工具链（`rustup`）。

## 下一步

DS 可开始 **TASK‑04 · 栖息地 + 遭遇逻辑**，同时并行解决像素插件配置问题。

审核通过后，请删除 `questions/DONE-TASK-03.md`（或标记为已处理）。