# Phase 1 Issue #02: 缺少 Cmd+B 侧边栏切换

## 严重程度: Minor

## 指派给: frontend-dev

## 问题描述

Roadmap 1.3 文件树章节要求 "前端: Cmd+B 切换侧边栏显示/隐藏"，但当前未实现该快捷键。

## 复现步骤

在应用中按 Cmd+B，侧边栏没有任何反应。

## 预期行为

按 Cmd+B 应切换侧边栏的显示/隐藏状态。

## 实际行为

无任何响应。App.svelte 的 `handleGlobalKeydown` 仅处理 Cmd+O，未包含 Cmd+B。
