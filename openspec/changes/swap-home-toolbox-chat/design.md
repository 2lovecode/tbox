# Design

## Context

当前 `src/router/main.ts` 将 `/` 绑到 `HomePage`（对话），`/toolbox` 绑到 `ToolboxPage`。`App.vue` 顶栏有「工具箱」按钮，`showSidebar` 在 `/` 与 `/agent-runs/:id` 为真。若干聊天导航硬编码 `push('/')`（SideBar、AgentRuns、欢迎态文案等）。See proposal.md - Why。

## Goals / Non-Goals

**Goals:**

- 用最少路由改动完成主次互换：`/` = 工具列表，`/chat` = 对话。
- 统一所有「回到会话」落点为 `/chat`；「回到应用首页」落点为 `/`。
- 保持 Spotlight、设置、具体工具页、轨迹详情能力不变。

**Non-Goals:**

- 不重构 `HomePage` / `ToolboxPage` 内部布局或状态管理。
- 不改 Rust Agent / 工具注册表 / SQLite schema。
- 不处理未归档 change 的规格合并（仅保证本仓库实现与本 change delta 一致）。

## Decisions

1. **`/` 直接挂 `ToolboxPage`，新增 `/chat` 挂 `HomePage`**  
   - 相对「仅 redirect `/` → `/toolbox`」更清晰：首页路径即产品主入口。  
   - 备选（聊天占用 `/toolbox`）路径语义错误，否决。

2. **`/toolbox` → `/` redirect；列表内 query 导航改为 `/`**  
   - `ToolboxPage` 现有 `push('/toolbox', { query })` 改为 `push('/', { query })`，避免循环依赖 redirect。  
   - 可选：redirect 时保留 `search` query（若实现成本低则做；否则列表状态靠组件内本地 state 即可）。

3. **顶栏按钮角色互换**  
   - 原 toolbox 按钮改为对话入口：`push('/chat')`，`active` 条件为 `route.path === '/chat' || route.path.startsWith('/agent-runs/')`。  
   - Logo / `Cmd+[` 保持回 `/`（现语义从「回聊天」变为「回工具首页」，符合新产品定位）。

4. **`showSidebar` 条件**  
   - 改为 `route.path === '/chat' || route.path.startsWith('/agent-runs/')`。  
   - SideBar / AgentRuns 所有 `push('/')` 聊天落点改为 `push('/chat')`。  
   - `PageHeader` 返回 `/` 保持不变（工具页回到工具首页）。

5. **设置页关闭落点**  
   - 无历史时 `push('/')` 保持（回工具首页）；从聊天进设置再返回仍可用 `back()`。

## Risks / Trade-offs

- [Risk] 遗漏某处 `push('/')` 导致「以为回聊天却回到工具列表」→ Mitigation：按 Grep 全量替换聊天语境落点，并在 tasks 列出核对清单（SideBar、AgentRuns、HomePage 文案、agent-runs redirect）。
- [Risk] 进行中的 `pnpm tauri dev` HMR 下 memory history 可能仍停在旧 `/` 语义 → Mitigation：手动冷启动验证一次。
- [Trade-off] `/toolbox` redirect 后 URL 不再保留「toolbox」字样 → 可接受；产品主入口统一为 `/`。

## Migration Plan

- 纯前端路由/导航变更，无数据迁移。
- 回滚：恢复路由表与顶栏/`showSidebar`/落点即可。
