# Ultimate Editor (UE) — 开发路线图

---

## 阶段总览

```
Phase 0:  项目脚手架           ██░░░░░░░░░░░░░░░░░░  ~1 天
Phase 1:  核心编辑器 + 文件树   ████████░░░░░░░░░░░░  ~2.5 周
Phase 2a: 大文件框架 + 视口     ██████████░░░░░░░░░░  ~2 周
Phase 2b: 大文件语法/搜索/Undo  ████████████░░░░░░░░  ~1.5 周
Phase 3:  主题与渐变色          █████████████░░░░░░░  ~1 周
Phase 4:  远程文件              ██████████████░░░░░░  ~1.5 周
Phase 5:  多窗口 + UI 完善      ████████████████░░░░  ~1 周
Phase 6:  端到端测试与发布       ████████████████████  ~1 周

MVP 总计: ~10-11 周
```

---

## Phase 0: 项目脚手架

**目标：** 项目能启动，空窗口能显示，代码规范就位。

| 任务 | 说明 |
|---|---|
| 初始化 Tauri 2.x + Svelte + TypeScript 项目 | `npm create tauri-app` |
| 配置 Vite 构建 | svelte.config.js + vite.config.ts |
| Rust 端基础结构 | main.rs + error.rs + commands/mod.rs |
| 前端基础结构 | App.svelte + main.ts + 目录骨架 |
| 代码规范配置 | ESLint + Prettier（前端）、cargo clippy + rustfmt（Rust） |
| .gitignore | Tauri 特定规则 (target/、node_modules/、dist/ 等) |
| CI 基础配置 | GitHub Actions: cargo check + cargo clippy + npm run build |
| 验证构建与运行 | `cargo tauri dev` 能打开空窗口 |

**产出：** 可运行的空壳应用，代码规范和 CI 就位。

---

## Phase 1: 核心编辑器 + 文件树（标准模式）

**目标：** 能打开 < 30MB 的 JSON/MD/YAML 文件，有语法高亮，能编辑、搜索、撤销和保存，有文件树侧边栏。

### 1.1 文件打开与显示

| 任务 | 说明 |
|---|---|
| Rust: 文件加载 (loader.rs) | memmap2 读取 → 编码检测 (chardetng) → UTF-8 转码 (encoding_rs) → 立即 unmap |
| Rust: Ropey 缓冲区 (buffer.rs) | 从 UTF-8 字节流构建 Rope |
| IPC: open_file 命令 | 标准模式下将完整文本发送给前端 |
| 前端: bridge/file.ts | 封装 open_file invoke 调用 |
| 前端: Editor.svelte | CodeMirror 6 基础集成，加载文档 |
| 前端: CM6 语言支持 | 接入 Lezer 的 lang-json、lang-markdown、lang-yaml |

### 1.2 编辑、搜索与撤销

| 任务 | 说明 |
|---|---|
| 前端: CM6 history 扩展 | setup.ts 中启用，绑定 Cmd+Z / Cmd+Shift+Z |
| 前端: CM6 search 扩展 | setup.ts 中启用，绑定 Cmd+F 搜索、Cmd+H 替换 |
| 前端: bridge/edit.ts | 编辑操作批量防抖 50ms，发送到 Rust |
| Rust: edit 命令 (edit.rs) | 接收批量编辑，更新 Ropey（影子副本） |
| Rust: 文件保存 (saver.rs) | 保存前 hash 校验 → encoding_rs 转回原编码 → 临时文件 → 原子 rename |
| IPC: save_file 命令 | 标准模式下 hash 校验 + fallback |
| 前端: 快捷键 Cmd+S 保存 | keybindings.ts 绑定 |

### 1.3 文件树侧边栏

| 任务 | 说明 |
|---|---|
| Rust: 目录遍历 | ignore crate，自动尊重 .gitignore |
| 前端: FileTree.svelte | 递归树形 Svelte 组件 |
| 功能 | 展开/折叠目录、点击打开文件、高亮当前文件 |
| 前端: Cmd+B | 切换侧边栏显示/隐藏 |

### 1.4 基础 UI

| 任务 | 说明 |
|---|---|
| TabBar.svelte | 标签栏，支持多文件切换 |
| StatusBar.svelte | 文件名、行号/列号、语言类型、编码 |
| 前端: Cmd+O 打开文件 | Tauri 原生文件选择对话框 |
| 前端: perf-probe.ts | 性能探针模块 + IPC 命令 `get_perf_metrics`，暴露 fps/延迟/白屏/token 数等指标 |
| Rust: get_perf_metrics 命令 | 透传前端探针数据 |

### 1.5 日志与错误处理

| 任务 | 说明 |
|---|---|
| Rust: tracing 初始化 | main.rs 中配置 tracing-subscriber |
| Rust: error.rs | thiserror 定义统一错误类型 |
| IPC 错误传播 | Rust 错误 → 前端 toast 通知 |

### 1.6 Phase 1 测试

| 任务 | 说明 |
|---|---|
| Rust: buffer_test.rs | Ropey 缓冲区构建、编辑、读取测试 |
| Rust: loader_test.rs | 文件加载 + 编码检测测试（UTF-8、GBK 样本文件） |
| QA: 调用 get_perf_metrics | 打开 < 30MB JSON 后: fileTreeNodeCount > 0, visibleTokenCount > 0 |
| 需人工验收 | 打开 JSON/MD/YAML 语法高亮颜色正确、编辑/撤销/搜索/保存 GUI 交互正常 |

**Phase 1 产出：** 一个能打开、编辑、搜索、撤销、保存文件的基础编辑器，有文件树和标签栏。

**验收标准：** 打开 < 30MB 的 JSON 文件，语法高亮正确，Cmd+F 能搜索，Cmd+Z 能撤销，Cmd+S 能保存，文件树能浏览目录。

---

## Phase 2a: 大文件框架 + 视口管理

**目标：** 能打开 ≥ 30MB 的文件，视口渲染流畅，能基础编辑（暂无语法高亮）。

### 2a.0 技术验证 (Spike, 1-2 天)

| 任务 | 说明 |
|---|---|
| CM6 视口模式原型验证 | 验证 CM6 能否被配置为只持有文本片段同时显示正确行号。测试方案：自定义 Text 适配 vs 超长占位文本+局部替换 vs StreamLanguage 流式模式 |
| 输出验证报告 | 确定可行方案或备选方案，如不可行需调整架构 |

**这是全项目最大的技术风险点，必须在正式开发 Phase 2a 之前完成验证。**

### 2a.1 大文件模式框架

| 任务 | 说明 |
|---|---|
| Rust: 文件打开时判断模式 | < 30MB → 标准模式，≥ 30MB → 大文件模式 |
| IPC: 大文件模式仅发送视口文本 + 元信息 | 总行数、文件大小、编码等 |
| 前端: large-file.ts | CM6 大文件模式适配层——自定义 EditorState/Text 适配，让 CM6 以视口片段作为文档，同时正确映射行号和滚动位置 |

### 2a.2 视口管理

| 任务 | 说明 |
|---|---|
| 前端: bridge/viewport.ts | 视口滚动时异步请求新视口文本 |
| Rust: viewport 命令 | 根据行范围从 Ropey 提取文本 |
| 前端: 预加载策略 | 缓冲视口上下各 2 屏高度文本，滚动到缓冲区边缘时异步拉取下一段 |
| 前端: 模拟滚动条 | Rust 提供总行数 → 前端根据比例模拟滚动条位置 |
| 前端: 行号跳转 (Ctrl+G) | 请求 Rust 端定位 → IPC 发送目标视口文本 |

### 2a.3 大文件编辑

| 任务 | 说明 |
|---|---|
| 前端: 大文件模式编辑 | CM6 立即更新视口文本，50ms 防抖后批量发送到 Rust |
| Rust: 大文件编辑 | Ropey O(log n) 更新，返回更新后总行数 |

### 2a.4 Phase 2a 测试

| 任务 | 说明 |
|---|---|
| QA: 调用 get_perf_metrics | 200MB JSON 打开后: fps > 55, viewportGaps = 0, lastEditLatency < 50ms |
| QA: 边界测试 | 30MB 附近文件的模式判定正确 |
| 需人工验收 | 快速滚动视觉流畅度 |

**Phase 2a 产出：** 能流畅打开和滚动几百 MB 文件，基础编辑可用，但无语法高亮。

**验收标准：** 200MB JSON 打开 < 3s，快速滚动流畅无白屏，能在文件中编辑文字。

---

## Phase 2b: 大文件语法高亮 + 搜索 + Undo

**目标：** 大文件模式下语法高亮、搜索、Undo/Redo 全部可用。

### 2b.1 Tree-sitter 语法高亮

| 任务 | 说明 |
|---|---|
| Rust: Tree-sitter 集成 (parser.rs) | tree-sitter-json / md / yaml |
| Rust: 后台线程解析 | Ropey O(1) clone 快照 → 后台 Tree-sitter 解析 |
| Rust: 分级策略 | 30-100MB 异步增量解析，> 100MB 仅解析视口区域 / 降级纯文本 |
| IPC: event 推送语法 token | 仅增量 diff，不传完整视口 token |
| 前端: bridge/syntax.ts | 监听语法 token 事件，应用到 CM6 Decoration |

### 2b.2 大文件搜索/替换

| 任务 | 说明 |
|---|---|
| Rust: 搜索引擎 (engine.rs) | regex crate 异步搜索 |
| IPC: event 流式推送搜索结果 | 每批 100 条，边搜边推 |
| 前端: SearchPanel.svelte | 大文件模式下的搜索/替换面板 UI |
| 前端: bridge/search.ts | 搜索请求 invoke + 结果事件监听 |

### 2b.3 大文件 Undo/Redo

| 任务 | 说明 |
|---|---|
| Rust: history.rs | 操作历史栈 (Insert/Delete/Replace) |
| Rust: 操作合并 | 连续同类型操作合并为一条 |
| Rust: 内存上限 | 历史栈超限时丢弃最早记录 |
| IPC: undo/redo 命令 | 执行后推送视口刷新 |

### 2b.4 Phase 2b 测试

| 任务 | 说明 |
|---|---|
| Rust: history_test.rs | Undo/Redo 操作历史栈测试 |
| Rust: search_test.rs | 搜索引擎正确性测试 |
| QA: 调用 get_perf_metrics | 200MB JSON: visibleTokenCount > 0 (语法 token 存在), 搜索响应 < 2s |
| QA: > 100MB 降级验证 | 确认降级为纯文本或仅视口解析，不崩溃 |
| 需人工验收 | 语法高亮颜色正确性 |

**Phase 2b 产出：** 大文件模式功能完整——语法高亮、搜索、Undo 全部可用。

**验收标准：** 200MB JSON 有语法高亮，搜索 < 2s 出结果，Undo/Redo 正常工作。

---

## Phase 3: 主题与渐变色 *(可与 Phase 4 并行开发)*

**目标：** 美观的深色主题 + 渐变色字体效果。

### 3.1 主题引擎

| 任务 | 说明 |
|---|---|
| 前端: theme/types.ts | 主题 JSON 类型定义（兼容 VS Code colors + tokenColors，扩展 gradients） |
| 前端: theme/engine.ts | CSS 变量注入 + CM6 Compartment 热切换 |
| 前端: 内置主题 | 移植 mdx 的 8 套主题配色 (Catppuccin, Dracula, Nord, Tokyo Night, Gruvbox, Solarized, One Dark, Monokai) |
| 前端: 主题切换 UI | Cmd+K Cmd+T 快捷键 |

### 3.2 渐变色字体

| 任务 | 说明 |
|---|---|
| 前端: gradient.ts | CM6 ViewPlugin + Mark Decoration |
| CSS: background-clip:text | 按 Token 类型渐变，短 token (< 3 字符) 回退纯色 |
| 前端: 渐变色 CSS 变量 | var(--gradient-keyword) 等，主题 JSON 中可定义 |

### 3.3 用户自定义主题

| 任务 | 说明 |
|---|---|
| 前端: 加载用户主题 | 从 app_data_dir/themes/ 读取 JSON |
| 主题热重载 | 文件修改后自动重新加载 |

### 3.4 Phase 3 测试

| 任务 | 说明 |
|---|---|
| 前端: theme.test.ts | 主题引擎测试（CSS 变量注入、Compartment 切换） |
| 前端: gradient.test.ts | 渐变色插件测试（token 映射、短 token 回退） |
| QA: 调用 get_perf_metrics | 切换主题后: gradientElementCount > 0 (渐变色 DOM 存在) |
| 需人工验收 | 8 套主题视觉效果、渐变色美观度 |

**Phase 3 产出：** 8 套内置主题 + 渐变色字体 + 用户可自定义主题。

**验收标准：** 8 套主题可切换，切换 < 16ms 无闪烁，关键字渐变色可见。

---

## Phase 4: 远程文件 *(可与 Phase 3 并行开发)*

**目标：** 通过 SSH/SFTP 打开和编辑远程服务器上的文件。

### 4.1 SSH 连接

| 任务 | 说明 |
|---|---|
| Rust: remote/provider.rs | RemoteFileProvider trait |
| Rust: remote/sftp.rs | russh + russh-sftp 实现 |
| Rust: 连接管理 | 连接池 + Keepalive + 自动重连 |
| Rust: 认证 | SSH key + 密码输入（MVP），后续接入系统 Keychain |

### 4.2 远程文件操作

| 任务 | 说明 |
|---|---|
| Rust: remote/cache.rs | LRU 本地缓存 (默认 2GB，可配置) |
| Rust: 文件下载 | SFTP 分块下载到缓存（256KB/块，4 路并发） |
| Rust: 文件上传 | 全量上传 (MVP 已知限制) |
| Rust: 冲突检测 | mtime + size 初筛 → BLAKE3 确认 |

### 4.3 远程文件 UI

| 任务 | 说明 |
|---|---|
| 前端: 远程连接对话框 | 输入 host/port/user/密码或 key 路径 |
| 前端: bridge/remote.ts | 连接/断开/列目录/打开文件 IPC |
| 前端: 远程文件指示 | 标签栏和状态栏显示远程标识 |

### 4.4 连接信息持久化

| 任务 | 说明 |
|---|---|
| 保存连接配置 | remote-connections.json（不含密码） |
| 最近连接列表 | 快速重连 |

### 4.5 Phase 4 测试

| 任务 | 说明 |
|---|---|
| SFTP 连接测试 | Docker 运行 SFTP 测试服务器，测试连接/断开/重连 |
| 文件传输测试 | 上传/下载正确性，大文件分块传输 |
| 冲突检测测试 | 模拟远程文件被修改，验证冲突提示 |

**Phase 4 产出：** 能通过 SFTP 打开/编辑/保存远程文件。

**验收标准：** 能通过 SSH 连接远程服务器，打开文件编辑后保存，断线能自动重连。

---

## Phase 5: 多窗口 + UI 完善

**目标：** 多窗口支持 + 命令面板 + 用户设置。

### 5.1 多窗口

| 任务 | 说明 |
|---|---|
| Rust: window.rs | 多窗口创建与管理 |
| Rust: 同文件共享 | 共享 Ropey 实例，单写多读 (MVP) |
| Rust: 变更广播 | 编辑窗口修改 → Rust 广播 → 只读窗口 CM6 同步 |
| 前端: Cmd+Shift+N | 新建窗口 |

### 5.2 命令面板

| 任务 | 说明 |
|---|---|
| 前端: CommandPalette.svelte | Cmd+Shift+P 打开 |
| 功能 | 模糊搜索命令、切换主题、打开文件、跳转行 |

### 5.3 自动保存与崩溃恢复

| 任务 | 说明 |
|---|---|
| Rust: swap 文件写入 | tokio 定时器，可配置间隔，写入 app_data_dir/swap/ |
| Rust: 启动检测 | 启动时扫描 swap 目录，检测未正常关闭的文件 |
| 前端: 恢复对话框 | 提示用户选择恢复或丢弃 |

### 5.4 用户设置

| 任务 | 说明 |
|---|---|
| settings.json | 字体、字号、自动保存间隔、主题、Tab 宽度等 |
| keybindings.json | 用户自定义快捷键覆盖 |
| recent-files.json | 最近打开文件列表 |

### 5.5 Phase 5 测试

| 任务 | 说明 |
|---|---|
| 多窗口测试 | 同文件双窗口打开，编辑窗口修改后只读窗口同步 |
| QA: 调用 get_perf_metrics | commandPaletteVisible = true (命令面板已挂载) |
| swap 文件测试 | 模拟崩溃后启动恢复 |
| 需人工验收 | 命令面板 UI 交互、多窗口视觉效果 |

**Phase 5 产出：** 完整的多窗口编辑器，有命令面板、可配置设置。

**验收标准：** 能开多个窗口，同文件单写多读正常，命令面板 Cmd+Shift+P 可用。

---

## Phase 6: 端到端测试与发布

**目标：** 性能基准验证、端到端测试、macOS 打包发布。

### 6.1 性能基准测试

| 指标 | 基准 | 验证方式 |
|---|---|---|
| 200MB JSON 打开 | < 3s | 计时 |
| 200MB JSON 滚动帧率 | > 55fps | `get_perf_metrics` → fps |
| 200MB JSON 全文搜索 | < 2s | 计时 |
| 200MB JSON 编辑延迟 | < 50ms | `get_perf_metrics` → lastEditLatency |
| 200MB JSON 无白屏 | viewportGaps = 0 | `get_perf_metrics` → viewportGaps |
| 500MB JSON 打开 | < 8s | 计时 |
| 主题切换延迟 | < 16ms | 计时 |
| 标准模式 < 30MB 打开 | < 500ms | 计时 |

### 6.2 端到端测试

| 任务 | 说明 |
|---|---|
| 全流程测试 | 打开文件 → 编辑 → 搜索 → 切换主题 → 保存 → 关闭 |
| 大文件边界 | 29MB/30MB/31MB 文件模式判定正确 |
| > 100MB 降级 | 降级为纯文本或仅视口解析，不崩溃 |
| 远程文件全流程 | 连接 → 打开 → 编辑 → 保存 → 断连重连 |
| swap 恢复 | 模拟崩溃后启动恢复 |
| 编码 | GBK/Shift-JIS 文件打开 → 编辑 → 保存后编码不变 |

### 6.3 macOS 发布

| 任务 | 说明 |
|---|---|
| macOS 适配 | 原生菜单栏、Dock 图标、文件关联 (.json/.md/.yaml) |
| 打包 | Tauri 构建 .dmg |
| 发布 | GitHub Release |

**Phase 6 产出：** 可发布的 MVP 版本。

**验收标准：** 性能基准全部达标，.dmg 安装后核心流程无 bug。

---

## MVP 范围明确

### 包含

- 本地文件打开/编辑/保存 (JSON/MD/YAML)
- 标准模式 + 大文件模式 (30MB 分界)
- 语法高亮 (Lezer + Tree-sitter)
- 搜索/替换 (标准模式 CM6 内置 + 大文件模式 Rust regex)
- Undo/Redo (标准模式 CM6 内置 + 大文件模式 Rust 历史栈)
- 8 套内置主题 + 渐变色字体
- 用户自定义主题
- SSH/SFTP 远程文件
- 多窗口 (单写多读)
- 文件树侧边栏
- 命令面板
- 快捷键 (兼容 VS Code, 可自定义)
- 自动保存 + 崩溃恢复 (swap 文件)
- macOS 平台

### 不包含（后续版本）

- Windows 平台（架构已支持 WebView2，仅 MVP 不测试/打包）
- LSP 智能提示/自动补全
- WebDAV / FTP 远程协议
- 多窗口同时编辑同一文件 (OT/CRDT)
- 远程文件差量上传 (rsync-over-SSH)
- 插件系统
- 系统 Keychain 集成（MVP 阶段 SSH key + 手动输入密码）
- Minimap
- Git 集成
- 终端面板

---

## 里程碑检查点

| 时间点 | 里程碑 | 验收标准 |
|---|---|---|
| Phase 0 完成 | 脚手架就绪 | `cargo tauri dev` 能打开空窗口，CI 通过 |
| Phase 1 完成 | 基础可用 | 打开/编辑/搜索/撤销/保存 < 30MB JSON，文件树可浏览 |
| Phase 2a 完成 | 大文件可打开 | 200MB JSON 打开 < 3s，滚动流畅，基础编辑可用 |
| Phase 2b 完成 | 大文件功能完整 | 200MB JSON 有语法高亮，搜索 < 2s，Undo 正常 |
| Phase 3 完成 | 好看 | 8 套主题可切换，渐变色字体可见 |
| Phase 4 完成 | 远程可用 | SFTP 打开远程文件并编辑保存 |
| Phase 5 完成 | 功能完整 | 多窗口 + 命令面板 + 用户设置 + swap 恢复全部可用 |
| Phase 6 完成 | 可发布 | 性能基准达标，.dmg 可安装 |
