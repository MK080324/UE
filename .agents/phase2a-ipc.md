# Phase 2a IPC 接口定义

## invoke 命令

### invoke 命令: open_file (扩展)
- 方向: 前端 → 后端
- 参数: `{ path: string }`
- 返回值（标准模式 < 30MB）: `{ content: string, language: string, encoding: string, file_size: number, line_count: number, mode: "standard" }`
- 返回值（大文件模式 ≥ 30MB）: `{ content: string, language: string, encoding: string, file_size: number, line_count: number, mode: "large", viewport_start: number, viewport_end: number }`
- 说明: 大文件模式下 content 仅包含初始视口文本（约前 500 行），viewport_start/end 为行号范围

### invoke 命令: get_viewport
- 方向: 前端 → 后端
- 参数: `{ path: string, start_line: number, end_line: number }`
- 返回值: `{ content: string, start_line: number, end_line: number, total_lines: number }`
- 说明: 从 Ropey 中提取指定行范围的文本。前端滚动到缓冲区边缘时调用

### invoke 命令: get_line_count
- 方向: 前端 → 后端
- 参数: `{ path: string }`
- 返回值: `{ line_count: number }`
- 说明: 获取文件总行数，用于模拟滚动条

### invoke 命令: goto_line
- 方向: 前端 → 后端
- 参数: `{ path: string, line: number }`
- 返回值: `{ content: string, start_line: number, end_line: number, total_lines: number }`
- 说明: 跳转到指定行，返回该行周围的视口文本

### invoke 命令: apply_edits (扩展)
- 方向: 前端 → 后端
- 参数: `{ path: string, edits: Array<{ from: number, to: number, insert: string }>, viewport_start: number }`
- 返回值: `{ success: boolean, total_lines: number }`
- 说明: 大文件模式下，from/to 是相对于 viewport_start 的字符偏移，Rust 端需转换为全局偏移。返回更新后的总行数

## event 事件

Phase 2a 暂不需要后端推送事件（语法高亮在 Phase 2b 中通过 event 推送）。
