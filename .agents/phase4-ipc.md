# Phase 4 IPC 接口定义

## invoke 命令

### invoke 命令: remote_connect
- 方向: 前端 → 后端
- 参数: `{ host: string, port: number, username: string, auth: { type: "password", password: string } | { type: "key", key_path: string } }`
- 返回值: `{ connection_id: string, success: boolean }`

### invoke 命令: remote_disconnect
- 方向: 前端 → 后端
- 参数: `{ connection_id: string }`
- 返回值: `{ success: boolean }`

### invoke 命令: remote_list_directory
- 方向: 前端 → 后端
- 参数: `{ connection_id: string, path: string }`
- 返回值: `{ entries: Array<{ name: string, path: string, is_dir: boolean, size: number | null }> }`

### invoke 命令: remote_open_file
- 方向: 前端 → 后端
- 参数: `{ connection_id: string, remote_path: string }`
- 返回值: 与 open_file 相同（标准或大文件模式），额外字段 `{ is_remote: true, connection_id: string }`

### invoke 命令: remote_save_file
- 方向: 前端 → 后端
- 参数: `{ connection_id: string, remote_path: string, local_cache_path: string }`
- 返回值: `{ success: boolean }`

### invoke 命令: list_saved_connections
- 方向: 前端 → 后端
- 参数: `{}`
- 返回值: `{ connections: Array<{ host: string, port: number, username: string, name: string }> }`

## event 事件

### event 事件: remote-status
- 方向: 后端 → 前端
- 载荷: `{ connection_id: string, status: "connected" | "disconnected" | "reconnecting" | "error", message?: string }`
- 触发时机: 连接状态变化时
