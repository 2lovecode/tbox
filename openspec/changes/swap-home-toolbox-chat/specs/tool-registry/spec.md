# Spec Delta

## MODIFIED Requirements

### Requirement: Frontend Route Mapping
每个工具页面 SHALL 可通过应用路由访问，且根路由工具列表 / 搜索入口的工具 id 能导航到对应页面。根路由 `/` MUST 渲染工具列表（承接原 `/toolbox` 网格）；`/toolbox` MUST 重定向到 `/`。

#### Scenario: Navigate from home by tool id
- **WHEN** 用户在根路由工具列表点击已注册工具卡片
- **THEN** 路由切换到该工具对应页面并可交互

#### Scenario: Navigate from search by tool id
- **WHEN** 用户在 Spotlight 中确认某个已注册工具
- **THEN** 路由切换到该工具对应页面并可交互

#### Scenario: Launch opens tool list
- **WHEN** 用户启动应用并进入根路由
- **THEN** 主区域展示工具列表（分类/卡片网格），而不是对话界面

#### Scenario: Legacy toolbox alias
- **WHEN** 用户访问 `/toolbox`（含可选 search query）
- **THEN** 应用重定向到 `/` 并保留等价的列表展示行为
