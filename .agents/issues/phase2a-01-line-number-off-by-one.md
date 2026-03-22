# Phase 2a Issue #01: 大文件模式行号 0-based/1-based 约定不一致

## 严重程度: Major

## 指派给: frontend-dev

## 问题描述

Rust 后端全部使用 **0-based** 行号（`viewport_start = 0` 表示第一行），但前端 `LargeFileAdapter` 的公式是按 **1-based** `_bufferStartLine` 编写的，导致大文件模式下多处行号偏移。

## 影响范围

### 1. 行号显示偏移 (large-file.ts:55)

```ts
formatNumber: (n: number) => String(n + this._bufferStartLine - 1),
```

当 Rust 返回 `viewport_start = 0` (0-based)，CM6 的 `n = 1` (第一行)：
- 当前结果: `1 + 0 - 1 = 0` → 显示 "0"
- 正确结果: 应显示 "1"

**修复**: `String(n + this._bufferStartLine)` — 0-based + 1-based n 刚好等于 1-based 全局行号

### 2. 无法滚动回首行 (large-file.ts:90, 103)

```ts
// line 90
const needFetchUp = topLocalLine <= threshold && this._bufferStartLine > 1;
// line 103
const newStart = Math.max(1, globalCenterLine - Math.floor(bufferSize / 2));
```

`> 1` 和 `Math.max(1, ...)` 导致 0-based 的第 0 行永远无法被重新获取。

**修复**: 改为 `> 0` 和 `Math.max(0, ...)`

### 3. goto_line 行号偏移 (Editor.svelte:99)

```ts
await adapter.gotoLine(line); // line 是用户输入的 1-based 行号
```

用户输入 "1"（期望跳到第一行），直接传给 Rust 的 0-based `goto_line` API，实际跳到第二行。

**修复**: 调用时转换 `await adapter.gotoLine(line - 1)`，或在 `LargeFileAdapter.gotoLine` 内部减 1

### 4. scrollToFraction 偏移 (large-file.ts:214-215)

```ts
const targetLine = Math.max(1, Math.round(fraction * (this._totalLines - 1)) + 1);
await this.gotoLine(targetLine);
```

`Math.max(1, ...)` 跳过首行；计算的 targetLine 也偏移了 1。

**修复**: `Math.max(0, Math.round(fraction * (this._totalLines - 1)))` 并确保 gotoLine 接收 0-based

## 预期行为

- 大文件模式下第一行显示行号 "1"
- 用户输入 "Go to line 1" 跳到第一行
- 自定义滚动条拖到顶部能回到第一行
- 滚动到顶部后能正确显示从第一行开始的内容

## 实际行为

- 第一行显示行号 "0"，所有行号均偏移 -1
- "Go to line 1" 跳到第二行
- 自定义滚动条和视口获取永远跳过第一行

## 修复建议

在前端统一处理 0-based/1-based 转换，保持 Rust API 使用 0-based 不变。需修改的文件：
- `src/lib/editor/large-file.ts`: 修复 formatNumber、checkAndFetch、scrollToFraction
- `src/lib/components/Editor.svelte`: gotoLine 调用处减 1
