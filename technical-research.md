# Ultimate Editor (UE) — 技术调研报告

---

## 一、应用框架 → Tauri 2.x

Rust 后端 + Web 前端的桌面应用框架。后端逻辑用 Rust，界面用 HTML/CSS/JS，借用系统自带 WebView 渲染。

**为什么选它：**
- 安装包仅 2.5~10 MB，内存 30~50 MB，启动 < 500ms
- Rust 后端天然适合大文件的高性能处理（Rope、mmap、Tree-sitter）
- Web 前端可直接用 CSS 实现渐变色字体和自定义主题
- 一套代码覆盖 macOS + Windows

**为什么不选 Electron：** 安装包 80~150 MB、内存 150~300 MB，与"轻量"定位矛盾。大文件处理受 V8 内存限制。

**为什么不选 Swift 原生：** 不跨平台，Windows 版需完全不同技术栈重写。渐变色字体需手动 Core Text 实现。

---

## 二、前端框架 → Svelte + TypeScript

编译时框架，将组件编译为直接操作 DOM 的原生 JS 代码，无虚拟 DOM 运行时。

**为什么选它：**
- 运行时仅 ~2KB（React ~40KB，Vue ~30KB），与项目"轻量"定位一致
- 无虚拟 DOM diff 开销，编辑器场景频繁 UI 更新时性能更好
- 自带状态管理（store），不需要额外引入 Zustand/Redux/Pinia
- CSS 作用域隔离内置，写主题系统更方便
- Tauri 官方模板直接支持

---

## 三、编辑器核心 → CodeMirror 6

运行在浏览器中的代码编辑器引擎，模块化架构，支持虚拟滚动和增量解析。

**为什么选它：**
- 虚拟滚动只渲染视口内 40~80 行 DOM，官方 Demo 支持数百万行文档
- Mark Decoration 系统可为任意 token 添加 CSS class，直接实现渐变色字体
- 包体积仅 ~150-300KB (gzip)
- JSON/MD/YAML 三种语言均有官方维护的 Lezer 解析器
- 不依赖 Web Worker，与 Tauri WebView 集成无坑
- Compartment 机制支持主题热切换

**为什么不选 Monaco：** `defineTheme` API 仅接受 HEX 纯色值，**不支持 CSS 渐变色**——直接排除。且 100MB+ 文件已知 OOM（Issue #1330），包体积 2.5~5MB。

**为什么不自研：** 成本极高（6-12+ 人月），CM6 的模块化架构已提供接近自研的定制自由度。

---

## 四、文本缓冲区 → Ropey

Rust 实现的 Rope 数据结构库。Rope 将长文本拆成小片段挂在平衡树上，编辑时只调整树的一小部分而非移动整个文档。

**为什么选它：**
- 插入/删除 O(log n)，每秒 180 万次随机插入
- 支持 O(1) 文档快照（clone），后台线程可拿快照做语法解析而不阻塞主线程
- Helix 编辑器生产环境验证，Rust 生态最成熟的 Rope 库

**为什么不选 Piece Table：** Rust 生态中无成熟独立库。

**为什么不选 Gap Buffer：** 大文件远距离编辑性能差 O(n)。

**为什么不选 Jumprope：** 编辑速度更快（3500万次/秒），但社区小、用户少，稳定性不如 Ropey。可后续评估切换。

---

## 五、文件加载 → memmap2

Rust 库，提供内存映射文件功能。让操作系统把文件映射到进程虚拟内存，按需加载实际用到的页面。

**为什么选它：**
- 打开 500MB 文件几乎瞬时（只建立映射，不实际读入内存）
- 零拷贝，数据不需要从内核缓冲区复制到用户空间
- 映射后流式构建 Rope，避免内存峰值翻倍

---

## 六、语法解析 → Tree-sitter

增量解析器框架。传统解析器每次文本变化重新解析整个文件；Tree-sitter 只重新解析受影响的部分。

**为什么选它：**
- 增量解析是大文件性能的关键
- JSON、Markdown、YAML 均有现成 grammar
- 可在 Rust 后台线程运行，配合 Ropey 的 O(1) clone 快照
- 按文件大小分级：< 10MB 同步、10-100MB 异步、> 100MB 仅解析可见区域

**注意事项：** Markdown 和 YAML 的 Tree-sitter grammar 在大文件下存在已知性能问题，> 100MB 需降级处理。

---

## 七、远程文件协议 → russh + russh-sftp (SSH/SFTP)

纯 Rust 实现的 SSH 协议库 + SFTP 扩展。通过 SSH 加密通道传输文件。

**为什么选它：**
- SSH/SFTP 是最通用的方案，覆盖几乎所有 Linux 服务器
- 全程加密，安全性最高
- 纯 Rust + 原生 Tokio async，与 Tauri 后端无缝集成
- 支持并发分块传输大文件

**后续扩展：** WebDAV（reqwest_dav，打通私有云）→ FTP（suppaftp，兼容传统 NAS）

---

## 八、渐变色实现 → CSS background-clip:text

CSS 技巧：给文字设渐变色背景，用 `background-clip: text` 裁剪到文字形状，设 `color: transparent` 露出渐变背景。

**为什么选它：**
- 实现简单，纯 CSS
- CM6 虚拟滚动下实际仅 40~80 行 DOM，性能影响可忽略
- 原生支持文字选择、复制、IME 输入法
- 通过 CSS 变量实现主题热切换

**为什么不选 Canvas/WebGL：** 需要自行实现文字选择、复制、IME 输入法，开发成本远超收益。

**渐变模式：**
- 默认：按 Token 类型渐变（每个关键字/字符串独立渐变，与虚拟滚动完美兼容）
- 可选：按行号渐变、全局渐变

---

## 九、主题系统 → CSS 变量 + CM6 Compartment

CSS 变量存储颜色值，Compartment 动态替换 CM6 主题扩展。

**为什么选它：**
- CSS 变量更新即时生效，不触发 reflow，主题切换 < 16ms
- Compartment 支持运行时替换 CM6 扩展，无需重建编辑器实例
- JSON 配置格式兼容 VS Code 主题（`colors` + `tokenColors`），扩展 `gradients` 字段支持渐变色

**主题参考：** mdx 项目的 8 套主题（Catppuccin、Dracula、Nord、Tokyo Night、Gruvbox、Solarized、One Dark、Monokai），其渐变色设计使用 gamma 校正插值（gamma=2.2）保证视觉均匀性。

---

## 十、快捷键方案 → 兼容 VS Code，支持自定义

**为什么：** VS Code 是用户量最大的编辑器，兼容其快捷键可零学习成本上手。提供 `keybindings.json` 支持用户自定义。

核心快捷键：

| 操作 | macOS | Windows |
|---|---|---|
| 保存 | `Cmd+S` | `Ctrl+S` |
| 打开文件 | `Cmd+O` | `Ctrl+O` |
| 新建窗口 | `Cmd+Shift+N` | `Ctrl+Shift+N` |
| 关闭标签 | `Cmd+W` | `Ctrl+W` |
| 查找 | `Cmd+F` | `Ctrl+F` |
| 替换 | `Cmd+H` | `Ctrl+H` |
| 命令面板 | `Cmd+Shift+P` | `Ctrl+Shift+P` |
| 切换主题 | `Cmd+K Cmd+T` | `Ctrl+K Ctrl+T` |
| 切换侧边栏 | `Cmd+B` | `Ctrl+B` |

---

## 十一、UI 设计风格 → 参考 mdx，现代深色风格

**参考来源：** [gowcar/mdx](https://github.com/gowcar/mdx)

**借鉴要点：**
- 标题使用双色渐变（H1、H2 各有独立渐变色对）
- 圆角边框设计（代码块、弹窗、搜索栏统一圆角风格）
- 深色主题为主，8 套主题覆盖不同审美偏好
- 每个主题不仅颜色不同，装饰元素（列表标记符号等）也不同
- 状态栏信息布局：文件名 | 行号 | 进度 | 主题名

**UE 可以超越 mdx 的地方：** mdx 受限于终端 RGB，UE 用 Web 渲染可实现多色停渐变、径向渐变、动画渐变等更丰富效果。

---

## 十二、文件树/侧边栏 → 纳入 MVP

**实现难度：中低（预估 2~3 天）**

- Tauri 提供 `readDir` API，Rust 侧可用 `walkdir` 高效遍历
- 文件树本质是递归树形 Svelte 组件
- MVP 只需：展开/折叠目录、点击打开文件、高亮当前文件

---

## 十三、构建工具 → Vite

前端构建工具，将 TypeScript/Svelte 源码编译打包为浏览器可运行的文件。

**为什么选它：** Tauri 官方默认方案，启动快、热更新快，社区主流。无需纠结。

---

## 十四、整体架构

```
┌─────────────────────────────────────────────────┐
│              Web 前端 (渲染层)                    │
│  Svelte + TypeScript + CodeMirror 6             │
│  ├── 虚拟滚动（仅渲染可见 40-80 行）              │
│  ├── CSS 渐变色字体 (background-clip:text)       │
│  ├── CSS 变量主题系统 (Compartment 热切换)        │
│  ├── 文件树侧边栏                                │
│  └── 多窗口 UI                                  │
├──────────── Tauri IPC Commands ──────────────────┤
│              Rust 后端 (核心引擎)                 │
│  ├── Ropey (Rope 文档存储, O(log n) 编辑)        │
│  ├── Tree-sitter (增量语法解析, 后台线程)         │
│  ├── memmap2 (大文件零拷贝加载)                   │
│  ├── russh (SSH/SFTP 远程文件)                   │
│  ├── tokio (异步 IO 运行时)                      │
│  └── 多窗口状态管理                               │
├─────────────────────────────────────────────────┤
│  macOS: WKWebView  │  Windows: WebView2          │
└─────────────────────────────────────────────────┘
```

---

## 十五、关键风险与缓解

| 风险 | 缓解措施 |
|---|---|
| WebView 跨平台渲染差异 | 早期引入 Windows 测试，建立跨平台 CSS 兼容测试 |
| Rust 学习曲线 | 核心团队至少 1 名 Rust 工程师 |
| MD/YAML 大文件 Tree-sitter 性能 | > 100MB 降级为纯文本或仅视口解析 |
| Tauri 生态年轻 | 核心插件已稳定，特殊需求自行 Rust 扩展 |
