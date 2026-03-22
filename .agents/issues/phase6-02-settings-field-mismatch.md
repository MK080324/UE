# Phase 6 Issue #02: 前后端 Settings 字段名不一致

## 严重程度: Minor

## 问题描述

Rust 端 `settings.rs` 的 `default_settings()` 使用的字段名与前端 `settings.ts` 的 `Settings` 接口字段名不一致，且数值尺度不同。

## 不一致对比

| 设置项 | Rust 端 (settings.rs:64-75) | 前端 (settings.ts:5-11) |
|--------|---------------------------|------------------------|
| Tab 宽度 | `tabWidth: 4` | `tabSize: 2` |
| 自动保存间隔 | `autoSaveIntervalSecs: 30` (秒) | `autoSaveInterval: 30000` (毫秒) |
| 默认主题 | `"monokai"` | `"catppuccin-mocha"` |
| 默认字号 | `fontSize: 14` | `fontSize: 13` |

## 影响

由于 Rust 端以 `serde_json::Value` 存储，不会导致崩溃。但当用户首次启动时：
1. Rust 返回默认设置含 `tabWidth: 4`
2. 前端合并后 `tabWidth` 被忽略（前端接口无此字段），`tabSize` 仍为 2
3. 用户保存设置后，文件中既有 `tabWidth` 也有 `tabSize`，造成冗余

## 建议修复

统一字段命名和默认值，推荐以前端的命名为准（`tabSize`, `autoSaveInterval`），Rust 端跟进。

## 指派给: rust-dev / frontend-dev (协调)
