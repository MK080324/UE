# Ultimate Editor (UE) — 项目指令

## 项目概述

UE 是一个高性能桌面代码编辑器，重点支持大文件（几十到几百 MB 的 JSON/MD/YAML）。
技术栈：Tauri 2.x + Svelte + TypeScript + CodeMirror 6（前端）+ Rust（后端）。

## 核心架构

双模式架构，30MB 为分界线：
- **标准模式 (< 30MB)**：CM6 持有完整文档，Lezer 前端解析，Rust 端 Ropey 做影子副本
- **大文件模式 (≥ 30MB)**：CM6 只是视口渲染器，Ropey 是 Source of Truth，Tree-sitter 后台解析

## 目录边界

- `src-tauri/` — Rust 后端代码，Rust Agent 负责
- `src/` — Svelte 前端代码，Frontend Agent 负责
- 根级配置文件（package.json、Cargo.toml、tauri.conf.json 等）— 谁需要谁改，改前通知对方

## IPC 通信约定

- `invoke`（前端→后端）：打开/保存文件、搜索请求、跳转行
- `event`（后端→前端）：语法 token 增量更新、搜索结果流
- 编辑操作：前端 50ms 防抖后批量发送到 Rust

### IPC 接口定义模板

Lead 在每个 Phase 开始前，必须按以下格式定义本 Phase 的所有 IPC 接口：

```
### invoke 命令: <命令名>
- 方向: 前端 → 后端
- 参数: { field: type, ... }
- 返回值（标准模式）: { field: type, ... }
- 返回值（大文件模式）: { field: type, ... }
- 错误: 可能的错误类型及含义

### event 事件: <事件名>
- 方向: 后端 → 前端
- 载荷: { field: type, ... }
- 触发时机: 何时发送
```

Rust Agent 和 Frontend Agent 必须严格按此接口开发。

## Agent Teams 工作流

### 角色

| 角色 | 职责 | 工作目录 |
|------|------|---------|
| **Lead** | 任务分解、IPC 接口定义、Phase 推进、生成测试矩阵 | 全局 |
| **Rust Agent** | 所有 Rust 后端开发（buffer、loader、parser、search、remote、window） | `src-tauri/` |
| **Frontend Agent** | 所有前端开发（Editor、FileTree、Theme、Bridge、CM6 集成） | `src/` |
| **QA Agent** | 代码评审、功能测试、性能测试、issue 产出 | 全局 |

### 流程

每个 Phase 按以下步骤执行：

1. **Lead 定义接口** — 按 IPC 接口定义模板，写明本 Phase 的所有接口
2. **并行开发** — Rust Agent 和 Frontend Agent 按接口并行实现各自部分
3. **接口沟通** — 如果需要调整接口，Agent 必须通过 SendMessage 通知对方和 Lead，并等待对方明确确认后才能继续开发。未确认前，相关任务标记为 blocked
4. **完成通知** — 每个 Agent 完成本 Phase 所有任务后，通过 SendMessage 向 Lead 发送完成通知，并更新任务列表状态为 completed。Lead 收到两个开发 Agent 的完成通知后，派发 QA Agent 验收
5. **QA 验收** — QA Agent 按 roadmap 中的验收标准测试，读取 `.agents/perf-metrics.json` 获取性能探针数据进行量化验证。仅"语法高亮颜色正确性"和"主题/渐变色视觉美观度"需要人工验收
6. **问题修复** — QA 发现的问题写入 `.agents/issues/` 并通知对应 Agent 修复
7. **通过 → 下一个 Phase**

### 并行策略

- Phase 0：**不需要 Team**，Lead 自己完成脚手架搭建。Phase 0 通过验证（`cargo tauri dev` 打开空窗口）后，再创建 teammates 进入 Phase 1
- Phase 1-2b：前后端按 IPC 接口并行，每个 Phase 完成后 QA 验收
- Phase 3 & 4：**全面并行** — Phase 3（主题/渐变色）纯前端，Phase 4（远程文件）纯后端
- Phase 5：前后端并行（多窗口需要协调，命令面板纯前端）
- Phase 6：QA Agent 主导，开发 Agent 修复问题

### Git 操作约定

- **Lead 负责所有 git 操作**（commit、push、branch）
- 开发 Agent 和 QA Agent 只写代码/测试，不做 git 操作
- 每个 Phase 验收通过后，Lead 做一次 commit

## 技术要求

### Rust 端
- 使用 Ropey 做文本缓冲区，memmap2 做文件加载
- Tree-sitter 做大文件语法解析，regex 做大文件搜索
- russh + russh-sftp 做远程文件
- 错误处理用 thiserror，日志用 tracing
- 所有异步操作使用 tokio

### 前端
- Svelte + TypeScript，Vite 构建
- CodeMirror 6 做编辑器核心
- CSS background-clip:text 实现渐变色
- CSS 变量 + CM6 Compartment 实现主题热切换
- bridge/ 层封装所有 IPC 调用

### 编码规范
- Rust：cargo clippy 零警告，cargo fmt
- 前端：ESLint + Prettier
- 命名：Rust 用 snake_case，前端用 camelCase
- 所有 IPC 命令在 commands/ 下按功能模块分文件

### GUI 自动化验收

Frontend Agent 在 Phase 1 实现 `src/lib/perf-probe.ts` 性能探针模块，通过 IPC 命令 `get_perf_metrics` 暴露以下指标供 QA Agent 自动验证：

- `fps`: 平均帧率
- `lastEditLatency`: 按键到渲染延迟 (ms)
- `viewportGaps`: 视口内未渲染区域数 (0 = 无白屏)
- `visibleTokenCount`: 当前视口语法 token 数
- `gradientElementCount`: 当前视口渐变色 DOM 元素数
- `fileTreeNodeCount`: 文件树已渲染节点数
- `commandPaletteVisible`: 命令面板是否已挂载

**数据获取路径**：前端在 dev 模式下自动将探针数据写入 `.agents/perf-metrics.json`，QA Agent 直接读取该文件即可验证。

QA Agent 通过读取此文件获取数值，按 roadmap 中各 Phase 定义的阈值判定 pass/fail。
仅"语法高亮颜色正确性"和"主题/渐变色视觉美观度"需要人工验收。

## 验收标准速查

| Phase | 关键验收标准 |
|-------|-------------|
| 0 | `cargo tauri dev` 能打开空窗口 |
| 1 | 打开/编辑/搜索/撤销/保存 < 30MB JSON，文件树可浏览 |
| 2a | 200MB JSON 打开 < 3s，滚动流畅，基础编辑可用 |
| 2b | 200MB JSON 有语法高亮，搜索 < 2s，Undo 正常 |
| 3 | 8 套主题可切换 < 16ms，渐变色字体可见 |
| 4 | SFTP 打开远程文件并编辑保存，断线自动重连 |
| 5 | 多窗口 + 命令面板 + 用户设置 + swap 恢复 |
| 6 | 性能基准全部达标，.dmg 可安装 |

## 参考文档

- 需求文档：`requirement.md`
- 技术调研：`technical-research.md`
- 技术架构：`structure.md`
- 开发路线图：`roadmap.md`
