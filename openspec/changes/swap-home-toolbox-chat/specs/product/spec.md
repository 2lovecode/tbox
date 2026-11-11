# Spec Delta

## MODIFIED Requirements

### Requirement: Target Users
系统 SHALL 优先服务后端工程师、测试工程师与运维工程师的日常开发与排查场景。工具发现入口 MUST 为根路由上的工具列表（及 Spotlight）；对话 Agent MUST 作为二级入口（独立路由），MUST NOT 占用根路由主界面。

#### Scenario: Tool discoverability for backend workflows
- **WHEN** 用户启动应用并进入根路由
- **THEN** 可发现编码转换、JSON/加密、时间、网络、数据库等后端常用类别的工具列表

#### Scenario: Chat is secondary entry
- **WHEN** 用户需要使用对话 Agent
- **THEN** 可通过顶栏对话入口进入独立聊天路由，而不是以根路由主界面呈现对话
