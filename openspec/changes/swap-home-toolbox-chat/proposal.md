# Proposal

## Why

产品主入口当前是对话（根路由 `/`），工具列表降级为 `/toolbox` 二级页；日常开发场景更需要「打开即见工具」。将工具列表与聊天的主次定位互换，恢复工具箱为默认首页，聊天作为顶栏二级入口。

## What Changes

- **BREAKING（导航语义）**：根路由 `/` 从对话页改为工具列表（现 `ToolboxPage`）；对话迁至 `/chat`。
- `/toolbox` 重定向到 `/`；`/agent-runs` 无 id 时重定向到 `/chat`。
- 顶栏原「工具箱」按钮改为「对话」，进入 `/chat`；Logo / `Cmd+[` 回到工具首页 `/`。
- 会话侧栏仅在 `/chat` 与 `/agent-runs/:id` 显示；新建/打开会话、轨迹返回、删除当前会话后的落点均指向 `/chat`。
- 对话欢迎态文案改为引导回工具列表（不再引导「打开工具箱」）。
- 更新 `product` / `agent-chat` / `tool-registry` 规格以反映新主次入口。

### Non-goals

- 不改 Agent 循环、LLM、Skill、轨迹持久化或导出逻辑。
- 不重做工具卡片 UI / 分类 / Spotlight 算法。
- 不引入 tab 壳、多窗口或侧栏常驻于工具首页。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `product`：工具发现入口恢复为根路由工具列表（及 Spotlight）；撤销「MUST NOT 依赖根路由工具网格」约束。
- `agent-chat`：对话首页从 `/` 改为 `/chat`；启动落点、从工具页返回会话、侧栏与轨迹导航目标同步更新。
- `tool-registry`：工具箱网格承接根路由 `/`，而非仅 `/toolbox`。

## Impact

- 前端路由：`src/router/main.ts`
- 壳层导航：`src/App.vue`（顶栏按钮、`showSidebar`、快捷键）
- 对话 / 侧栏 / 轨迹：`src/views/HomePage.vue`、`src/layout/SideBar.vue`、`src/views/AgentRuns.vue`
- 工具列表：`src/views/ToolboxPage.vue`（内部 `/toolbox` query 导航改为 `/`）
- 通用返回：`src/components/PageHeader.vue`、`src/views/SettingsPage.vue`
- 无新 Rust command / 无工具 id 变更
