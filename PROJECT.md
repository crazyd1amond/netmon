# Netmon - 网络幽灵捕捉游戏

> 一个基于 Tauri 的 macOS 桌面应用，通过本地代理捕获网络流量，在浏览时随机遭遇并捕捉网络幽灵精灵。

**版本**: v0.1.0 (v2.0)  
**平台**: macOS (Apple Silicon)  
**开发语言**: Rust + TypeScript  
**框架**: Tauri 2.0

---

## 项目概述

Netmon 是一个创新的桌面游戏应用，将网络浏览与精灵收集游戏结合。用户在日常浏览网页时，应用会通过本地 HTTP 代理监听网络流量，根据访问的域名随机触发"遭遇"事件，弹出精灵捕捉窗口。捕获的精灵可以设置为桌面宠物，在屏幕上自由移动。

### 核心特性

- **无感知代理**: 自动配置系统 HTTP 代理，无需浏览器扩展
- **随机遭遇**: 基于访问域名的随机遭遇机制
- **精灵收集**: 多种稀有度的网络幽灵精灵
- **桌面宠物**: 捕获的精灵可作为桌面宠物显示
- **全屏覆盖**: 使用 NSPanel 技术，精灵可显示在全屏应用之上
- **系统托盘**: 简洁的托盘图标和菜单控制

---

## 技术架构

### 技术栈

**后端 (Rust)**
- Tauri 2.0 - 跨平台桌面应用框架
- tokio - 异步运行时
- tokio-tungstenite - WebSocket 服务器
- rusqlite - SQLite 数据库
- objc2-app-kit - macOS 原生 API (NSPanel)

**前端 (TypeScript)**
- Vite - 构建工具
- TypeScript - 类型安全
- 原生 DOM API - 无框架依赖

**系统集成**
- macOS 系统代理 API
- NSPanel (全屏 Space 覆盖)
- 系统托盘 (tray-icon)
- 全局快捷键 (global-shortcut)

### 架构设计

```
┌─────────────────────────────────────────────────────────────┐
│                        用户浏览器                              │
│                    (系统代理已配置)                            │
└────────────────────┬────────────────────────────────────────┘
                     │ HTTP/HTTPS 请求
                     ↓
┌─────────────────────────────────────────────────────────────┐
│                   本地 HTTP 代理服务器                         │
│                  (127.0.0.1:8080)                            │
│  - 转发所有请求到目标服务器                                     │
│  - 记录访问的域名                                              │
│  - 触发遭遇检测                                                │
└────────────────────┬────────────────────────────────────────┘
                     │ 遭遇事件
                     ↓
┌─────────────────────────────────────────────────────────────┐
│                   WebSocket 服务器                            │
│                  (127.0.0.1:3030)                            │
│  - 推送遭遇事件到前端                                          │
│  - 实时通信                                                   │
└────────────────────┬────────────────────────────────────────┘
                     │ 事件推送
                     ↓
┌─────────────────────────────────────────────────────────────┐
│                      Tauri 应用                               │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │ 遭遇窗口      │  │ 仓库窗口      │  │ 桌宠窗口      │      │
│  │ (NSPanel)    │  │ (NSWindow)   │  │ (NSPanel)    │      │
│  │ - 精灵展示    │  │ - 精灵列表    │  │ - 桌面宠物    │      │
│  │ - 捕捉交互    │  │ - 设置桌宠    │  │ - 可拖动      │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
│                                                              │
│  ┌──────────────────────────────────────────────────────┐  │
│  │              SQLite 数据库                             │  │
│  │  - species (精灵种类)                                  │  │
│  │  - collection (用户收藏)                               │  │
│  │  - visits (访问记录)                                   │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

### 核心模块

**Rust 后端模块** (`app/src-tauri/src/`)

| 模块 | 文件 | 功能 |
|------|------|------|
| 主程序 | `lib.rs` | 应用入口、窗口管理、托盘、快捷键 |
| 代理服务器 | `proxy_server.rs` | HTTP 代理服务器，转发请求 |
| 系统代理 | `system_proxy.rs` | macOS 系统代理配置 |
| WebSocket | `ws_server.rs` | 实时事件推送 |
| 数据库 | `db.rs` | SQLite 数据库操作 |
| 遭遇系统 | `encounter.rs` | 遭遇触发逻辑 |
| 精灵栖息地 | `habitat.rs` | 域名与精灵关联 |
| 访问记录 | `visit.rs` | 访问历史管理 |
| NSPanel | `native_overlay.rs` | macOS NSPanel 窗口管理 |

**前端模块** (`app/src/`)

| 文件 | 功能 |
|------|------|
| `encounter.ts` | 遭遇窗口逻辑 |
| `collection.ts` | 仓库窗口逻辑 |
| `pet.ts` | 桌宠窗口逻辑 |
| `encounter.html` | 遭遇窗口 UI |
| `collection.html` | 仓库窗口 UI |
| `pet.html` | 桌宠窗口 UI |

---

## 已实现功能

### MVP 功能 (v1.0)

✅ **TASK-01**: 数据库初始化
- SQLite 数据库创建
- species / collection / visits 表结构

✅ **TASK-02**: 本地 HTTP 代理
- 监听 127.0.0.1:8080
- 转发 HTTP/HTTPS 请求
- 域名捕获

✅ **TASK-03**: 系统代理配置
- 自动配置 macOS 系统代理
- 启动时启用，退出时恢复
- 崩溃恢复机制

✅ **TASK-04**: WebSocket 推送
- 实时事件推送到前端
- 遭遇事件通知

✅ **TASK-05**: 遭遇与捕捉
- 随机遭遇触发
- 精灵展示窗口
- 捕捉交互

✅ **TASK-06**: 仓库与桌宠
- 精灵收藏列表
- 设置桌面宠物
- 全局快捷键 (Cmd+Shift+P)

✅ **TASK-07**: 本地 HTTP 代理替代浏览器扩展
- 移除浏览器扩展依赖
- 纯本地代理方案

✅ **TASK-08**: 信号处理与日志优化
- SIGINT/SIGTERM 信号处理
- 日志静默处理
- 光标定位修复

### v2.0 功能

✅ **TASK-V2-01**: NSPanel 全屏覆盖
- 使用 NSPanel 替代 NSWindow
- 精灵可显示在全屏应用之上
- 跨 Space 显示

✅ **TASK-V2-02**: 系统托盘
- 托盘图标（亮色/暗色模式适配）
- 右键菜单：打开仓库 / 退出
- 左键点击切换仓库窗口

⏸️ **TASK-V2-03**: 扩充精灵
- 当前：2 只精灵 (bitling, cachix)
- 目标：6-8 只精灵，覆盖 common/rare/epic/legendary

✅ **TASK-V2-04**: 打包与测试
- 生成 .app bundle (11MB)
- 生成 .dmg 安装包 (4.3MB)
- 端到端测试清单

---

## 项目结构

```
新项目/
├── app/                          # Tauri 应用主目录
│   ├── src/                      # 前端源码
│   │   ├── encounter.ts          # 遭遇窗口逻辑
│   │   ├── collection.ts         # 仓库窗口逻辑
│   │   ├── pet.ts                # 桌宠窗口逻辑
│   │   ├── encounter.html        # 遭遇窗口 UI
│   │   ├── collection.html       # 仓库窗口 UI
│   │   ├── pet.html              # 桌宠窗口 UI
│   │   └── assets/               # 前端资源
│   │       └── sprites/          # 精灵素材
│   │           ├── bitling/      # 比特灵 (common)
│   │           ├── cachix/       # 缓存兽 (common)
│   │           └── phantom_byte/ # 幻影字节 (rare)
│   ├── src-tauri/                # Rust 后端
│   │   ├── src/                  # Rust 源码
│   │   │   ├── lib.rs            # 主程序入口
│   │   │   ├── proxy_server.rs   # HTTP 代理服务器
│   │   │   ├── system_proxy.rs   # 系统代理配置
│   │   │   ├── ws_server.rs      # WebSocket 服务器
│   │   │   ├── db.rs             # 数据库操作
│   │   │   ├── encounter.rs      # 遭遇系统
│   │   │   ├── habitat.rs        # 精灵栖息地
│   │   │   ├── visit.rs          # 访问记录
│   │   │   └── native_overlay.rs # NSPanel 管理
│   │   ├── resources/            # 资源文件
│   │   │   └── species.json      # 精灵配置
│   │   ├── icons/                # 应用图标
│   │   │   ├── icon-tray.png     # 托盘图标
│   │   │   └── icon-tray@2x.png  # Retina 托盘图标
│   │   ├── Cargo.toml            # Rust 依赖配置
│   │   └── tauri.conf.json       # Tauri 配置
│   ├── package.json              # Node.js 依赖
│   └── vite.config.ts            # Vite 配置
├── docs/                         # 项目文档
│   ├── 00_项目总览.md
│   ├── 01_架构设计.md
│   ├── 02_MVP任务清单.md
│   ├── 03_精灵素材规范.md
│   └── 05_v2.0任务清单.md
├── TODO.md                       # 任务清单
├── test-e2e.md                   # 端到端测试清单
├── PROJECT.md                    # 本文档
└── README.md                     # 项目说明

构建产物/
└── app/src-tauri/target/release/bundle/
    ├── macos/
    │   └── Netmon.app            # macOS 应用程序包 (11MB)
    └── dmg/
        └── Netmon_0.1.0_aarch64.dmg  # DMG 安装包 (4.3MB)
```

---

## 开发指南

### 环境要求

- macOS 12.0+
- Rust 1.70+
- Node.js 18+
- pnpm 8+
- Xcode Command Line Tools

### 安装依赖

```bash
cd app
pnpm install
```

### 开发模式

```bash
cd app
pnpm tauri dev
```

### 构建发布版本

```bash
cd app
pnpm tauri build
```

构建产物位于：
- `.app`: `app/src-tauri/target/release/bundle/macos/Netmon.app`
- `.dmg`: `app/src-tauri/target/release/bundle/dmg/Netmon_0.1.0_aarch64.dmg`

### 数据库位置

开发模式：
```
~/Library/Application Support/com.jojo.netmon/netmon.db
```

生产模式：
```
~/Library/Application Support/com.jojo.netmon/netmon.db
```

### 系统代理状态文件

```
~/Library/Application Support/com.jojo.netmon/proxy_state.json
```

---

## 核心机制

### 1. 遭遇触发机制

```rust
// encounter.rs
pub fn should_spawn(host: &str, last_ts: Option<i64>, now: i64) -> bool {
    // 冷却时间：60 秒
    if let Some(last) = last_ts {
        if now - last < 60 {
            return false;
        }
    }
    
    // 10% 概率触发遭遇
    let mut rng = rand::thread_rng();
    rng.gen::<f64>() < 0.1
}
```

### 2. NSPanel 全屏覆盖

```rust
// native_overlay.rs
// 将 Tauri 的 NSWindow 转换为 NSPanel
pub fn convert_to_panel(window: &WebviewWindow) -> Option<Retained<NSPanel>> {
    let ns_win = window.ns_window()?;
    let content_view = ns_win.contentView()?;
    
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        ns_win.frame(),
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    
    panel.setFloatingPanel(true);
    panel.setLevel(1000); // NSScreenSaverWindowLevel
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces |
        NSWindowCollectionBehavior::FullScreenAuxiliary
    );
    panel.setContentView(Some(&content_view));
    ns_win.orderOut(None); // 隐藏原窗口
    
    Some(panel)
}
```

### 3. 系统代理配置

```rust
// system_proxy.rs
pub fn enable_system_proxy(service: &str, port: u16) -> Result<()> {
    Command::new("networksetup")
        .args(&["-setwebproxy", service, "127.0.0.1", &port.to_string()])
        .output()?;
    
    Command::new("networksetup")
        .args(&["-setsecurewebproxy", service, "127.0.0.1", &port.to_string()])
        .output()?;
    
    Ok(())
}

pub fn disable_system_proxy(service: &str) -> Result<()> {
    Command::new("networksetup")
        .args(&["-setwebproxystate", service, "off"])
        .output()?;
    
    Command::new("networksetup")
        .args(&["-setsecurewebproxystate", service, "off"])
        .output()?;
    
    Ok(())
}
```

### 4. 崩溃恢复

```rust
// lib.rs setup()
// 检测上次是否崩溃，清理旧代理设置
if let Ok(state_content) = fs::read_to_string(&state_path) {
    if let Ok(old_state) = serde_json::from_str::<ProxyState>(&state_content) {
        println!("Detected previous crash, cleaning up old proxy...");
        let _ = system_proxy::disable_system_proxy(&old_state.service);
    }
}
```

---

## 精灵系统

### 精灵配置

精灵配置文件：`app/src-tauri/resources/species.json`

```json
[
  {
    "id": "bitling",
    "name": "比特灵",
    "element": "ghost",
    "rarity": "common",
    "asset_dir": "assets/sprites/bitling",
    "description": "由零散数据方块组成的最基础网络幽灵，好奇又胆小。"
  }
]
```

### 精灵素材规范

每个精灵需要 8 个动画帧：
- `idle_01.png` ~ `idle_04.png` - 静止动画（4帧）
- `walk_01.png` ~ `walk_04.png` - 行走动画（4帧）

尺寸：64×64 像素，RGBA 格式

### 稀有度系统

| 稀有度 | 英文 | 颜色 | 遭遇概率 |
|--------|------|------|----------|
| 普通 | common | 灰色 | 70% |
| 稀有 | rare | 蓝色 | 20% |
| 史诗 | epic | 紫色 | 8% |
| 传说 | legendary | 金色 | 2% |

---

## 快捷键

| 快捷键 | 功能 |
|--------|------|
| `Cmd+Shift+P` | 切换仓库窗口显示/隐藏 |
| `Cmd+Q` | 退出应用（清理代理） |

---

## 系统托盘

**左键点击**: 切换仓库窗口显示/隐藏

**右键菜单**:
- 打开仓库
- 退出

---

## 测试

### 端到端测试

参考 `test-e2e.md` 进行完整的端到端测试，包括：
- 应用启动测试
- 系统托盘测试
- 全局快捷键测试
- NSPanel 全屏覆盖测试
- 仓库窗口测试
- 代理服务器测试
- 退出与清理测试
- 性能测试
- 边界情况测试
- 打包验证

### 手动测试流程

1. **启动应用**
   ```bash
   open app/src-tauri/target/release/bundle/macos/Netmon.app
   ```

2. **验证系统代理**
   ```bash
   networksetup -getwebproxy Wi-Fi
   ```
   应显示：
   ```
   Enabled: Yes
   Server: 127.0.0.1
   Port: 8080
   ```

3. **触发遭遇**
   - 打开浏览器
   - 访问任意网站
   - 等待遭遇窗口弹出（10% 概率，60秒冷却）

4. **测试全屏覆盖**
   - 浏览器进入全屏模式（绿色按钮）
   - 触发遭遇
   - 精灵应显示在全屏浏览器之上

5. **测试托盘**
   - 点击托盘图标
   - 仓库窗口显示/隐藏

6. **正常退出**
   - 托盘菜单 → 退出
   - 验证代理已清理：
     ```bash
     networksetup -getwebproxy Wi-Fi
     ```
     应显示 `Enabled: No`

---

## 已知问题

### 警告（非阻塞）

- `habitat::hostname_category` 未使用（预留功能）
- `encounter::catch_rate` 未使用（预留功能）
- 部分代理连接超时日志（正常现象）

### 限制

- 仅支持 macOS（Tauri 跨平台，但 NSPanel 是 macOS 专有）
- 需要系统代理权限
- 全屏覆盖仅在 macOS 上有效

---

## 性能指标

- **应用大小**: 11MB (.app), 4.3MB (.dmg)
- **内存占用**: ~50MB (空闲), ~80MB (活跃)
- **CPU 占用**: <1% (空闲), <5% (代理活跃)
- **启动时间**: <3 秒
- **编译时间**: ~45 秒 (release)

---

## 未来计划

### 短期 (v2.1)

- [ ] 完成精灵扩充（6-8 只精灵）
- [ ] 精灵图鉴界面
- [ ] 精灵详情页面
- [ ] 音效系统

### 中期 (v3.0)

- [ ] 精灵进化系统
- [ ] 精灵技能系统
- [ ] 成就系统
- [ ] 数据统计面板

### 长期

- [ ] 多平台支持（Windows, Linux）
- [ ] 云同步
- [ ] 社交功能
- [ ] 精灵交易

---

## 贡献指南

### 代码风格

- Rust: 遵循 `rustfmt` 标准
- TypeScript: 遵循 ESLint 配置
- 提交信息: 遵循 Conventional Commits

### 提交流程

1. Fork 项目
2. 创建功能分支
3. 提交代码
4. 创建 Pull Request

---

## 许可证

MIT License

---

## 联系方式

- 作者: Jojo
- 项目: Netmon
- 版本: v0.1.0 (v2.0)

---

**最后更新**: 2026-04-20
