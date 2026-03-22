# Phase 2b IPC 接口定义

## invoke 命令

### invoke 命令: search_file
- 方向: 前端 → 后端
- 参数: `{ path: string, query: string, is_regex: boolean, case_sensitive: boolean }`
- 返回值: `{ request_id: string }`
- 说明: 启动异步搜索，结果通过 event 流式推送

### invoke 命令: cancel_search
- 方向: 前端 → 后端
- 参数: `{ request_id: string }`
- 返回值: `{ success: boolean }`

### invoke 命令: replace_all
- 方向: 前端 → 后端
- 参数: `{ path: string, query: string, replacement: string, is_regex: boolean, case_sensitive: boolean }`
- 返回值: `{ count: number, total_lines: number }`

### invoke 命令: undo
- 方向: 前端 → 后端
- 参数: `{ path: string }`
- 返回值: `{ success: boolean, content: string, start_line: number, end_line: number, total_lines: number }`
- 说明: 执行 undo，返回操作影响区域的视口文本

### invoke 命令: redo
- 方向: 前端 → 后端
- 参数: `{ path: string }`
- 返回值: `{ success: boolean, content: string, start_line: number, end_line: number, total_lines: number }`

## event 事件

### event 事件: syntax-tokens
- 方向: 后端 → 前端
- 载荷: `{ path: string, tokens: Array<{ start_line: number, start_col: number, end_line: number, end_col: number, token_type: string }>, version: number }`
- 触发时机: Tree-sitter 解析完成后推送视口范围内的语法 token（仅增量 diff）

### event 事件: search-results
- 方向: 后端 → 前端
- 载荷: `{ request_id: string, matches: Array<{ line: number, col_start: number, col_end: number, text: string }>, is_final: boolean, total_matches: number }`
- 触发时机: 每批 100 条结果推送一次，is_final=true 表示搜索完成
