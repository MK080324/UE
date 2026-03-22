# Phase 5 IPC 接口定义

## invoke 命令

### invoke 命令: create_window
- 方向: 前端 → 后端
- 参数: `{ file_path?: string }`
- 返回值: `{ window_id: string }`

### invoke 命令: get_swap_files
- 方向: 前端 → 后端
- 参数: `{}`
- 返回值: `{ files: Array<{ original_path: string, swap_path: string, modified_time: string }> }`

### invoke 命令: recover_swap_file
- 方向: 前端 → 后端
- 参数: `{ swap_path: string }`
- 返回值: 与 open_file 相同

### invoke 命令: discard_swap_file
- 方向: 前端 → 后端
- 参数: `{ swap_path: string }`
- 返回值: `{ success: boolean }`

### invoke 命令: save_settings
- 方向: 前端 → 后端
- 参数: `{ settings: object }`
- 返回值: `{ success: boolean }`

### invoke 命令: load_settings
- 方向: 前端 → 后端
- 参数: `{}`
- 返回值: `{ settings: object }`

## event 事件

### event 事件: file-changed
- 方向: 后端 → 前端
- 载荷: `{ path: string, window_id: string, changes: Array<EditOp> }`
- 触发时机: 多窗口模式下，一个窗口编辑后广播给其他窗口

### event 事件: swap-written
- 方向: 后端 → 前端
- 载荷: `{ path: string, swap_path: string }`
- 触发时机: swap 文件定时写入完成
