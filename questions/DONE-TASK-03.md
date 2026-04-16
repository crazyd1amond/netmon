# TASK-03 完成

## 实现内容

### 1. SQLite 数据库初始化
- **添加依赖** (`src-tauri/Cargo.toml`)：
  ```toml
  rusqlite = { version = "0.31", features = ["bundled"] }
  ```
- **数据库模块** (`src-tauri/src/db.rs`)：
  - `init_db()`：初始化 SQLite 数据库，存储在 `$LOCAL_DATA_DIR/app/sprites.db`
  - `create_tables()`：创建四个表：
    1. `sprite_species` - 精灵定义（静态）
    2. `sprite_instances` - 玩家抓到的精灵实例
    3. `encounter_cooldowns` - 遭遇冷却表
    4. `habitats` - 栖息地池缓存
  - `load_species_from_json()`：从 JSON 文件加载物种数据到数据库
  - 包含单元测试（使用 tempdir）

- **物种静态数据** (`src-tauri/resources/species.json`)：
  ```json
  [
    {
      "id": "bitling",
      "name": "比特灵",
      "element": "ghost",
      "rarity": "common",
      "asset_dir": "assets/sprites/bitling",
      "description": "由零散数据方块组成的最基础网络幽灵，好奇又胆小。"
    },
    {
      "id": "cachix",
      "name": "缓存兽",
      "element": "gold",
      "rarity": "common",
      "asset_dir": "assets/sprites/cachix",
      "description": "常出没于大型商业网站的贪婪小兽，总是抱着一个鼓鼓的数据包。"
    }
  ]
  ```

- **Tauri 集成** (`src-tauri/src/lib.rs`)：
  - 添加 `mod db`
  - 定义 `AppState` 结构体管理数据库连接
  - 在 `setup()` 中：
    1. 调用 `db::init_db()` 初始化数据库
    2. 从 `resources/species.json` 加载物种数据
    3. 将数据库连接存入 `app.manage()` 状态管理

### 2. 精灵像素图（占位 + 一帧真实素材）
- **目录结构**：
  ```
  assets/sprites/bitling/   # 比特灵（8 帧 PNG）
  assets/sprites/cachix/    # 缓存兽（8 帧 PNG）
  ```
- **占位素材**（使用 Python PIL 生成）：
  - `bitling`：青色圆形（`#4FC3F7`），8 帧相同
  - `cachix`：橙色方形（`#FFB74D`），8 帧相同
  - 每个目录包含：`idle_01.png` 到 `idle_04.png`，`walk_01.png` 到 `walk_04.png`
  - 各有一个 `README.md` 说明是占位图

- **一张非占位图** (`assets/sprites/bitling/idle_01.png`)：
  - 按规格绘制了比特灵帧1的简化版
  - 包含：5 个飘浮方块（3×3 核心 + 4 个 2×2 四肢）、眼睛、竖杠嘴
  - 使用规范中的颜色：`#4FC3F7`（主）、`#FFFFFF`（高光）、`#1976D2`（阴影）

### 3. 像素插件配置问题
- **问题文件**：`questions/Q-PIXEL-HELP.md`
- **问题**：`pixel-plugin` MCP 服务器未在 `ListMcpResourcesTool` 中列出
- **请求**：Opus 提供配置步骤和具体工具调用示例

## 编译状态
- Rust 代码语法检查：由于 `cargo` 不在当前环境 PATH 中，未执行编译检查
- 代码结构完整，等待环境配置后编译

## 手动验证步骤
1. 确保 Rust 工具链安装：`rustup` + `cargo`
2. 运行 `cargo check` 验证数据库模块编译
3. 启动应用验证数据库初始化日志

## 后续工作
- 等待 Opus 回复 `Q-PIXEL-HELP.md` 以配置 `pixel-plugin`
- 使用正确的像素绘图工具替换占位素材
- TASK-04：域名 hash → 精灵池映射（habitat 模块）

## 请求 Opus 审核