# Phase 1 Issue #03: App.svelte 中未使用的 handleOpen 导入

## 严重程度: Minor

## 指派给: frontend-dev

## 问题描述

`src/App.svelte:8` 导入了 `handleOpen`，但实际未在组件中使用。打开文件功能由本地定义的 `openFileDialog` 函数处理。

## 预期行为

不应有未使用的导入。要么移除 `handleOpen` 导入，要么使用它替代本地的 `openFileDialog`。

## 实际行为

```typescript
import { handleOpen } from "./lib/editor/keybindings"; // 未使用
```
