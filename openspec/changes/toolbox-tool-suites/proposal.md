## Why

工具箱里 JSON 相关工具（处理 / 转实体类 / 对比 / 转 Query）与编码相关工具（Base64 / 编码转换 / 字符编码）各自占一张卡片，同类入口分散、列表冗长；部分转换类工具输入输出左右并排，长文本时阅读宽度不足，且输入/输出区域高度固定无法按需调整。

## What Changes

- 工具箱列表把同类工具聚合为「工具集」卡片：
  - **JSON工具集**：成员 id 9（JSON处理）、12（JSON转实体类）、13（JSON对比）、34（JSON转Query参数）。
  - **编码工具集**：成员 id 19（编码转换）、10（Base64）、33（字符编码）。
- 工具箱列表移除分类筛选栏（「全部工具 / 开发工具 / …」标签），始终展示全部工具卡片；聚合后卡片数量已较少，分类筛选不再必要。
- 点击工具集卡片进入首个成员页面；成员页面上方（壳层）出现工具集子导航（标签栏），可在成员之间切换。
- 所有原路由（`/json-tool`、`/json-to-entity`、`/json-diff`、`/json-to-query`、`/base64-tool`、`/encoding-tools`、`/charset-tools`）保持可访问；Spotlight 与 Agent 仍按原工具 id / 路由直达具体成员。
- 输入→输出型转换页面改为上下布局（视情况）：Base64 工具、编码转换工具由左右并排改为上下；对比类（JSON对比、文本对比）保持左右并排。
- 上下布局的输入/输出区之间提供可拖拽分隔条，可调整上下区域高度比例，并按页面记忆。
- 应用主窗口设定最小尺寸，避免缩得过小导致布局错乱（窗口本身保持可调整大小）。

## Capabilities

### Modified Capabilities

- `tool-registry`: 工具箱列表新增工具集聚合展示与成员子导航；转换类页面布局与可调整分隔条。

## Impact

- 前端：`src/views/ToolboxPage.vue`、新增 `src/config/toolSuites.ts`、`src/components/ToolSuiteNav.vue`、`src/components/ResizableSplit.vue`、`src/App.vue`（壳层挂载子导航）；布局改动页面 `Base64Tool.vue`、`tools/EncodingTools.vue`。
- Tauri：`src-tauri/tauri.conf.json` 主窗口 `minWidth` / `minHeight`。
- 无 Rust command、SQLite 工具 id、路由路径、Agent 工具注册的变化。
- Non-goals：
  - 不删除或合并 SQLite 中的工具记录，不改工具 id。
  - 不重写各成员页面的业务逻辑，也不把多个页面合并成单一组件。
  - 不聚合哈希、JWT、国密等加密类工具（不属于「编码」）。
  - 不改变 Spotlight 搜索结果（仍展示具体成员工具）。
  - 不删除 SQLite 中的分类表与工具分类关联（仅前端不再展示筛选）。
