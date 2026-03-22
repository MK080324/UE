# Ultimate Editor

高性能桌面代码编辑器，专为大文件（100MB+）打造，支持渐变色语法高亮和自定义主题。

技术栈：**Tauri 2** + **Svelte 5** + **CodeMirror 6** + **Rust**

## 功能特性

- **大文件支持** — 流畅打开和编辑数百 MB 的文件，滚动丝滑，响应即时
- **双模式架构** — 标准模式（< 30MB，完整 CM6）和大文件模式（>= 30MB，Ropey + Tree-sitter 后端）
- **语法高亮** — 支持 JSON、Markdown、YAML，标准模式用 Lezer，大文件模式用 Tree-sitter
- **8 套内置主题** — Catppuccin Mocha、Dracula、Nord、Tokyo Night、Gruvbox、Solarized、One Dark、Monokai
- **渐变色字体** — CSS `background-clip: text` 实现语法 token 颜色渐变
- **远程文件** — 通过 SSH/SFTP 打开和编辑远程服务器上的文件
- **多窗口** — 支持多个编辑器窗口，同文件单写多读自动同步
- **命令面板** — `Cmd+Shift+P` 快速访问所有命令
- **崩溃恢复** — 每 30 秒自动保存 swap 文件，启动时自动检测并提示恢复
- **跨平台** — macOS（已支持），Windows（计划中）

## 截图

*即将添加*

## 快速开始

### 环境要求

- [Node.js](https://nodejs.org/) >= 18
- [Rust](https://rustup.rs/) >= 1.77
- npm

### 开发

```bash
# 安装依赖
npm install

# 启动开发服务器
npx tauri dev
```

### 打包

```bash
# 构建 .dmg（macOS）
npx tauri build
```

产出文件：`src-tauri/target/release/bundle/dmg/Ultimate Editor_0.1.0_x64.dmg`

## 快捷键

| 快捷键 | 功能 |
|--------|------|
| `Cmd+O` | 打开文件 |
| `Cmd+S` | 保存文件 |
| `Cmd+W` | 关闭标签 |
| `Cmd+B` | 显示/隐藏侧边栏 |
| `Cmd+F` | 查找 |
| `Cmd+H` | 查找替换 |
| `Cmd+Z` | 撤销 |
| `Cmd+Shift+Z` | 重做 |
| `Cmd+Shift+P` | 命令面板 |
| `Cmd+Shift+N` | 新建窗口 |
| `Cmd+K Cmd+T` | 切换主题 |
| `Ctrl+G` | 跳转到行 |

## 架构

```
┌─────────────────────────────────────────┐
│         Svelte + CodeMirror 6           │
│        （UI、标准模式编辑）               │
├──────────── Tauri IPC ──────────────────┤
│             Rust 后端                    │
│  Ropey（缓冲区）+ Tree-sitter（语法）    │
│  regex（搜索）+ russh（SSH/SFTP）        │
│  memmap2（加载）+ blake3（哈希）         │
└─────────────────────────────────────────┘
```

| 组件 | 技术 |
|------|------|
| 应用框架 | Tauri 2.x |
| 前端 | Svelte 5 + TypeScript + Vite |
| 编辑器 | CodeMirror 6 |
| 文本缓冲区 | Ropey |
| 文件加载 | memmap2 + chardetng + encoding_rs |
| 语法解析（大文件） | Tree-sitter |
| 搜索引擎（大文件） | regex crate |
| 远程文件 | russh + russh-sftp |
| 主题系统 | CSS 变量 + CM6 Compartment |

## 项目结构

```
src/                        # Svelte 前端
├── lib/
│   ├── components/         # Editor、FileTree、TabBar、StatusBar 等组件
│   ├── bridge/             # IPC 封装层（file、edit、viewport、search、syntax、remote）
│   ├── editor/             # CM6 配置、快捷键、渐变色、大文件适配
│   ├── theme/              # 主题引擎、8 套内置主题
│   └── stores/             # Svelte 状态管理（editor、files、settings）
src-tauri/                  # Rust 后端
├── src/
│   ├── commands/           # Tauri IPC 命令
│   ├── document/           # Ropey 缓冲区、加载器、保存器、历史栈、swap
│   ├── syntax/             # Tree-sitter 解析器
│   ├── search/             # 异步 regex 搜索引擎
│   └── remote/             # SSH/SFTP 连接、LRU 缓存
```

## 许可证

[MIT](LICENSE)
