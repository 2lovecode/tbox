## Why

同一次抽取可能先给出旧偏好，再给出更正。写入时如果只看批次开始前的记忆，两个值会同时生效，下一轮对话也会读到过时的偏好。

## What Changes

- 按候选顺序消歧，同批成功写入的值立即参与后续判断。
- 连续更新的修订时间相同时，先撤销最后写入的修订。

## Capabilities

### New Capabilities

无。

### Modified Capabilities

- `user-memory` 补充同批更正、去重和撤销的行为。

## Impact

限于 `src-tauri/src/agent/memory.rs` 和内存数据库测试。无前端、命令、工具注册或表结构变更。

## Non-goals

不调整抽取顺序、相似度阈值或清理已有重复记录。
