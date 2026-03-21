# Phase 1 Issue #01: 缺少 Rust 单元测试

## 严重程度: Major

## 指派给: rust-dev

## 问题描述

`cargo test` 运行 0 个测试。Phase 1 Roadmap 明确要求：
- `buffer_test.rs` — Ropey 缓冲区构建、编辑、读取测试
- `loader_test.rs` — 文件加载 + 编码检测测试（UTF-8、GBK 样本文件）

当前没有任何单元测试。

## 复现步骤

```bash
cd src-tauri && cargo test
```

输出:
```
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

## 预期行为

至少包含以下测试：
1. **buffer 测试**: DocumentBuffer 构建、apply_edits（插入/删除/替换）、边界条件（空文档、超范围索引）、set_content
2. **loader 测试**: load_file 读取 UTF-8 文件、detect_language 扩展名识别、空文件处理

## 实际行为

0 个测试，无任何测试覆盖。
