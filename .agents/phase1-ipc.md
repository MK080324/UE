# Phase 1 IPC 接口定义

## invoke 命令

### invoke 命令: open_file
- 方向: 前端 → 后端
- 参数: `{ path: string }`
- 返回值（标准模式）: `{ content: string, language: string, encoding: string, file_size: number, line_count: number, mode: "standard" }`
- 错误: `IoError`（文件不存在）, `EncodingError`（编码检测失败）

### invoke 命令: save_file
- 方向: 前端 → 后端
- 参数: `{ path: string, content: string }`
- 返回值: `{ success: boolean }`
- 错误: `IoError`（写入失败）, `HashMismatch`（标准模式下 hash 不一致时使用前端内容做 fallback）

### invoke 命令: apply_edits
- 方向: 前端 → 后端
- 参数: `{ path: string, edits: Array<{ from: number, to: number, insert: string }> }`
- 返回值: `{ success: boolean }`
- 说明: 前端 50ms 防抖后批量发送到 Rust，更新 Ropey 影子副本

### invoke 命令: list_directory
- 方向: 前端 → 后端
- 参数: `{ path: string }`
- 返回值: `{ entries: Array<{ name: string, path: string, is_dir: boolean, size: number | null }> }`
- 说明: 使用 ignore crate，自动尊重 .gitignore
- 错误: `IoError`（目录不存在或无权限）

### invoke 命令: get_perf_metrics
- 方向: 前端 → 后端
- 参数: `{ metrics: string }` (JSON 序列化的前端探针数据)
- 返回值: `{ success: boolean }`
- 说明: 前端将探针数据发送给后端，后端透传/存储。dev 模式下同时写入 `.agents/perf-metrics.json`

## event 事件

Phase 1 标准模式下不需要后端推送事件（语法解析和搜索都由前端 CM6 内置处理）。
