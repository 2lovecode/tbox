## 1. 工具集聚合

- [x] 1.1 新增 `src/config/toolSuites.ts` 定义 JSON工具集 / 编码工具集及成员；验证：`pnpm exec vue-tsc --noEmit`
- [x] 1.2 `ToolboxPage.vue` 渲染时用工具集卡片替换成员卡片，点击进入首个成员；验证：手动打开工具箱，全部 / 开发工具分类 / 搜索「JSON对比」均只见工具集卡片
- [x] 1.3 新增 `ToolSuiteNav.vue` 并在 App 壳层 RouterView 上方按路由渲染（覆盖 7 个成员页面）；验证：手动在成员间切换，Spotlight 直达成员时子导航可见

- [x] 1.4 `ToolboxPage.vue` 移除分类筛选栏与按分类过滤；验证：`vue-tsc`，手动打开工具箱不见分类标签

## 2. 布局与尺寸

- [x] 2.1 新增 `ResizableSplit.vue`（纵向拖拽、20%–80%、localStorage 记忆、双击复位）；验证：`vue-tsc`
- [x] 2.2 `Base64Tool.vue`、`EncodingTools.vue` 改为上下布局并使用 `ResizableSplit`；验证：手动拖拽并重新进入页面
- [x] 2.3 `tauri.conf.json` 主窗口设置 `minWidth: 900` / `minHeight: 600`；验证：`pnpm tauri dev` 下缩小窗口

## 3. 收尾

- [x] 3.1 `pnpm build` 通过；`openspec validate toolbox-tool-suites` 通过
