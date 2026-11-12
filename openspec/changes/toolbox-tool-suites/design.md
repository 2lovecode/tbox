## Context

工具卡片来自 SQLite 工具表，前端 `ToolboxPage.vue` 用 `routerMap` 把工具 id 映射到路由。Agent 页面工具、Spotlight、快捷键（`useToolShortcuts(route)`）都依赖成员页面的现有路由，因此聚合只能发生在展示层。

## Goals / Non-Goals

**Goals:** 工具箱列表减少同类卡片；成员页面之间一键切换；转换页阅读宽度更大、输入输出高度可调。

**Non-Goals:** 不改数据库与工具 id；不合并组件实现；不改 Agent / Spotlight 行为。

## Decisions

1. **工具集是前端展示配置**（`src/config/toolSuites.ts`）：定义 `id / name / description / icon / gradient / members[{toolId, route, label, icon}]`。ToolboxPage 在渲染时：成员中位置最靠前的那个工具（在当前过滤结果中首个出现的成员）被替换为工具集卡片，其余成员隐藏。工具集卡片的分类归属取其成员的分类，搜索时只要任一成员命中即展示工具集卡片。
   - 备选：在 SQLite 新增「套件」工具记录 → 需要迁移、会影响 Spotlight/Laya 路由与 Agent 选工具，拒绝。
2. **子导航组件 `ToolSuiteNav`**：根据当前路由找到所属工具集，渲染成员标签栏（`router.replace` 切换，避免历史堆积）；不属于任何工具集时不渲染。组件放在 App 壳层 `RouterView` 上方统一渲染，成员页面无需改动；壳层给路由页 `flex: 1 1 0` 让出导航高度。
3. **上下布局 + `ResizableSplit`**：纵向两栏组件，容器高度 `clamp(420px, calc(100vh - 300px), 1200px)`，分隔条拖拽改变上栏占比（限制 20%–80%），比例按 `storageKey` 写入 `localStorage`，双击分隔条恢复默认 50%。只用于 Base64 与编码转换这两个原本左右并排的页面；JSON处理工具原本已是上下堆叠，保留其 textarea 纵向 resize。
4. **对比类保持左右**：JSON对比 / 文本对比 需要逐行对照，左右并排更合适，不改。
5. **窗口最小尺寸**：`minWidth: 900, minHeight: 600`；`resizable` 默认即为 true，无需显式配置。

6. **移除分类筛选**：ToolboxPage 删除分类标签栏与按分类过滤逻辑，标题固定为「全部工具」；分类数据仍由后端加载进 store（不改 Rust / SQLite），便于日后恢复。

## Risks / Trade-offs

- 工具集卡片取代成员卡片后，用户在工具箱列表无法直接看到成员名称 → 卡片描述列出成员，且子导航可一键切换。
- `localStorage` 比例在窗口高度变化后按比例生效，不存像素值，避免越界。
