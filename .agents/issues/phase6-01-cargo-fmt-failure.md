# Phase 6 Issue #01: cargo fmt --check 失败

## 严重程度: Major (Blocking)

## 问题描述

`cargo fmt --check` 检测到多个文件的代码格式不符合 rustfmt 标准。这是 QA 验收标准中的阻塞项。

## 受影响文件

1. `src-tauri/src/commands/file.rs` — import 排序（`use crate::document::swap as swap_util` 位置不对）
2. `src-tauri/src/commands/remote.rs` — 闭包格式化（`any(|c| ...)` 应换行）
3. `src-tauri/src/commands/search.rs` — 回调参数格式化（`search_rope_lines` 的回调缩进）
4. `src-tauri/src/commands/viewport.rs` — 函数签名换行（`get_line_count` 签名应合并为一行）
5. `src-tauri/src/commands/window.rs` — builder 链式调用格式化
6. `src-tauri/src/document/buffer.rs` — 方法链式调用格式化（`char_to_line`）
7. `src-tauri/src/document/history.rs` — 格式化差异

## 复现步骤

```bash
cd src-tauri && cargo fmt --check
```

## 预期行为

`cargo fmt --check` 应该返回退出码 0，无任何 diff 输出。

## 实际行为

返回非零退出码，输出多处格式差异。

## 修复方案

运行 `cd src-tauri && cargo fmt` 即可自动修复所有格式问题。

## 指派给: rust-dev
