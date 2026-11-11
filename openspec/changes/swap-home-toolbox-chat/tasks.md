# Tasks

## 1. 路由表

- [x] 1.1 在 `src/router/main.ts`：`/` → `ToolboxPage`；新增 `/chat` → `HomePage`；`/toolbox` redirect `/`；`/agent-runs` redirect `/chat`。验证：读路由表确认四处绑定正确。
- [x] 1.2 调整 `ToolboxPage.vue` 内所有 `push('/toolbox'…)` 为 `push('/'…)`（含 search query）。验证：在列表页改搜索 URL 不落到 `/toolbox`。

## 2. 壳层导航

- [x] 2.1 `App.vue`：顶栏按钮改为「对话」→ `/chat`；`active` 覆盖 `/chat` 与 `/agent-runs/*`；`showSidebar` 改为 `/chat` 与 `/agent-runs/:id`。验证：工具首页无侧栏；进聊天有侧栏；按钮高亮正确。
- [x] 2.2 确认 Logo / `Cmd+[` / 设置无历史回退仍指向 `/`（工具首页）。验证：从工具页与聊天页分别点 Logo 均回到工具列表。

## 3. 聊天落点

- [x] 3.1 `SideBar.vue`：新建/打开/删除后导航改为 `/chat`。验证：侧栏操作后 URL 为 `/chat`。
- [x] 3.2 `AgentRuns.vue`：返回会话 / 删除后落点改为 `/chat`。验证：轨迹详情返回后进入对话页而非工具列表。
- [x] 3.3 `HomePage.vue` 欢迎态文案去掉「打开工具箱」，改为引导回工具列表；检查页内是否还有错误的 `/` 聊天语义。验证：空态文案可读且符合二级入口。

## 4. 回归核对

- [x] 4.1 Grep `'/toolbox'`、`push('/')`、`path: '/'` 相关导航，确认工具回链与聊天回链无交叉错误（`PageHeader` 回 `/` 保留）。验证：Grep 结果与 design 决策一致。
- [x] 4.2 手动冷启动：根路由见工具列表 → 顶栏进聊天 → 新建对话 → 打开工具 → 返回首页；访问 `/toolbox` 应落到 `/`。验证：上述路径均符合 specs 场景。
