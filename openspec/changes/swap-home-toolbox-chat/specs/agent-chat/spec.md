# Spec Delta

## MODIFIED Requirements

### Requirement: Conversation Homepage
系统 SHALL 将独立路由 `/chat` 渲染为当前对话，而不是工具卡片网格。应用根路由 `/` MUST NOT 再承载对话主界面。

#### Scenario: Launch opens chat
- **WHEN** 用户进入 `/chat`（含顶栏对话入口）
- **THEN** 主区域展示对话界面（空态欢迎或当前会话），而不是工具卡片列表；启动根路由 `/` MUST NOT 默认展示对话

#### Scenario: Return from tool page
- **WHEN** 用户从某一工具页经顶栏对话入口（或等价方式）进入 `/chat`，或从会话轨迹详情返回会话
- **THEN** 应用导航至 `/chat` 并展示离开前的那条会话（若尚无会话则展示空态），而不是工具网格

## ADDED Requirements

### Requirement: Chat Secondary Navigation
系统 SHALL 提供顶栏「对话」入口进入 `/chat`；会话侧栏（新建对话、历史列表）MUST 仅在 `/chat` 与会话轨迹详情路由可见。新建对话、打开历史会话、删除当前会话后的导航落点 MUST 为 `/chat`。兼容路径 `/toolbox` MUST 重定向到工具首页 `/`；无 id 的 `/agent-runs` MUST 重定向到 `/chat`。

#### Scenario: Header opens chat
- **WHEN** 用户点击顶栏对话按钮
- **THEN** 路由切换到 `/chat` 并显示会话侧栏

#### Scenario: Sidebar hidden on tool home
- **WHEN** 用户位于根路由工具列表或具体工具页
- **THEN** 会话侧栏 MUST NOT 显示

#### Scenario: New chat lands on chat route
- **WHEN** 用户点击新建对话
- **THEN** 应用导航至 `/chat` 并展示空态草稿（尚未持久化）

#### Scenario: Legacy toolbox path redirects
- **WHEN** 用户访问 `/toolbox`
- **THEN** 应用重定向到 `/`
