## 1. OpenSpec 与工具集配置

- [x] 1.1 创建 `openspec/changes/toolbox-category-suites/`（`proposal.md`、`design.md`、`specs/tool-registry/spec.md`、`tasks.md`）；验证：`openspec validate toolbox-category-suites`
- [x] 1.2 更新 `src/config/toolSuites.ts`，将 `TOOL_SUITES` 扩展为 11 个大类工具集（覆盖 29 个工具），保留 8 个独立工具（共 19 张卡片）；验证：静态一致性脚本确认无重复 id/route、图标均存在且总数匹配 37

## 2. 搜索态导航与验证

- [x] 2.1 更新 `src/views/ToolboxPage.vue`，在搜索命中工具集成员时记录 `matchedRoute` 并在点击卡片时直达命中成员（非搜索态仍进入首个成员）；验证：`pnpm build`（含 `vue-tsc --noEmit`）通过
- [x] 2.2 确认 `git status --short` 仅包含预期改动且未破坏工作区既有未提交变更
