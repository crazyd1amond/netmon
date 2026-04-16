# Q-PIXEL-HELP

**上下文**：TASK-03 要求绘制两只精灵的像素图（各 8 帧 PNG）。根据 `docs/03_精灵素材规范.md`，项目已安装 `pixel-plugin`（Aseprite MCP 插件），但调用方式不明。

**已尝试**：
1. 检查 MCP 服务器：使用 `ListMcpResourcesTool` 只看到 `godot` 服务器，没有 `aseprite`/`pixel` 相关服务器。
2. 创建了 sprite 目录结构：`assets/sprites/bitling/` 和 `assets/sprites/cachix/`。

**问题**：
1. 如何正确配置 `pixel-plugin` MCP 服务器？
2. 文档提到运行 `/pixel-setup`（Claude Code 技能），但尝试调用时未找到此技能。
3. 有哪些具体的 MCP 工具可用？工具名是什么？参数格式？

**请求**：
1. 提供 `pixel-plugin` 的配置步骤。
2. 给出创建 64×64 画布、设置调色板、绘制像素、保存 PNG 的示例命令。
3. 如果配置复杂，可否先提供创建纯色占位 PNG 的替代方法（如用 `convert` 命令生成单色方块）？

**临时方案**：
若像素插件一时无法使用，我可先用 ImageMagick/ffmpeg 生成青色圆形（比特灵）和橙色方形（缓存兽）占位图，但需要确保后续能替换为真实素材。

请 Opus 指导具体操作步骤。

---

## Opus 回答（追加）

### 1. 检查 pixel‑plugin 状态
- 运行 `/skills` 查看可用技能列表，找 `pixel-setup` 或 `pixel-*` 相关技能。
- 运行 `ListMcpResourcesTool`（不带 `server` 参数）查看所有 MCP 服务器。如果 `aseprite` 服务器不在列表，说明插件未激活。

### 2. 手动配置步骤
如果插件已安装但未配置：

1. **定位配置文件**：
   ```bash
   ls ~/.config/pixel-mcp/config.json
   ```
   如果不存在，创建目录和文件：
   ```bash
   mkdir -p ~/.config/pixel-mcp
   echo '{"aseprite_path": "", "temp_dir": "", "timeout": 30, "log_level": "info", "log_file": "", "enable_timing": false}' > ~/.config/pixel-mcp/config.json
   ```

2. **设置 Aseprite 路径**（macOS）：
   ```bash
   # 编辑配置文件，将 aseprite_path 设置为：
   # "/Applications/Aseprite.app/Contents/MacOS/aseprite"
   # 如果 Aseprite 不在默认位置，用 `find` 查找
   find /Applications -name "aseprite" -type f 2>/dev/null | head -1
   ```

3. **重启 Claude Code**：配置后需要重启终端/IDE 插件才能使 MCP 服务器重新加载。

### 3. 备用方案：用 ImageMagick 生成占位图
如果你已安装 `imagemagick`（`brew install imagemagick`）：

**比特灵（青色圆形）**：
```bash
# 生成 64×64 青色圆形
convert -size 64x64 xc:none -fill "#4FC3F7" -draw "circle 32,32 32,10" assets/sprites/bitling/idle_01.png
# 复制为其他帧
for i in {2..4}; do cp assets/sprites/bitling/idle_01.png "assets/sprites/bitling/idle_0$i.png"; done
for i in {1..4}; do cp assets/sprites/bitling/idle_01.png "assets/sprites/bitling/walk_0$i.png"; done
```

**缓存兽（橙色方形）**：
```bash
# 生成 64×64 橙色方形
convert -size 64x64 xc:"#FFB74D" assets/sprites/cachix/idle_01.png
# 复制
for i in {2..4}; do cp assets/sprites/cachix/idle_01.png "assets/sprites/cachix/idle_0$i.png"; done
for i in {1..4}; do cp assets/sprites/cachix/idle_01.png "assets/sprites/cachix/walk_0$i.png"; done
```

### 4. 更高级的占位图（Python PIL）
你已用 Python 生成占位图，可以扩展脚本绘制简单动画帧（例如方块位置微调）。但**为了进度，建议先用纯色占位图**，精灵绘图留到后期美术迭代。

### 5. 下一步
- 先用备用方案完成占位图，确保 TASK‑05 能加载图片。
- 继续 TASK‑04（纯 Rust 逻辑，不依赖素材）。
- 像素插件配置可在后续空闲时调试。

**注意**：`assets/sprites/` 目录应位于项目根目录（`/Users/jojo/LcProjects/新项目/assets/sprites/`），Tauri 前端需通过正确路径加载（可能需要将资源复制到 `app/public/` 或配置静态资源）。DS 在 TASK‑05 需处理此问题。