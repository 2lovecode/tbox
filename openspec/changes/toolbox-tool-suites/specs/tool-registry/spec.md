## ADDED Requirements

### Requirement: Toolbox Groups Related Tools Into Suites
工具箱列表 SHALL 将 JSON 相关工具（id 9、12、13、34）聚合为一张「JSON工具集」卡片，将编码相关工具（id 19、10、33）聚合为一张「编码工具集」卡片；成员工具 MUST NOT 再以独立卡片出现在工具箱列表中。聚合 MUST 只发生在展示层，工具注册元数据（id、名称、分类、标签）保持不变。

#### Scenario: Toolbox shows one card per suite
- **WHEN** 用户进入工具箱列表
- **THEN** 页面显示一张 JSON工具集卡片和一张编码工具集卡片，不显示其成员的独立卡片

#### Scenario: Search matches a suite member
- **WHEN** 用户在工具箱搜索框输入只命中某个成员工具的关键词（例如「JSON对比」）
- **THEN** 结果中显示该成员所属的工具集卡片

#### Scenario: Open a suite
- **WHEN** 用户点击工具集卡片
- **THEN** 路由切换到该工具集首个成员页面

### Requirement: Suite Member Navigation
属于工具集的成员页面 SHALL 在页头下方展示工具集子导航，列出全部成员并高亮当前成员；用户点击其他成员 MUST 切换到该成员原有路由。成员原路由 MUST 保持可直接访问，Spotlight 与 Agent 仍可按原工具 id 直达成员页面。

#### Scenario: Switch between suite members
- **WHEN** 用户位于 `/json-tool` 并点击子导航中的「JSON对比」
- **THEN** 路由切换到 `/json-diff`，子导航高亮「JSON对比」

#### Scenario: Direct navigation still works
- **WHEN** 用户在 Spotlight 中确认「Base64工具」
- **THEN** 路由切换到 `/base64-tool`，页面同时显示编码工具集子导航

### Requirement: Conversion Pages Use Adjustable Stacked Layout
原本输入/输出左右并排的转换页面（Base64 工具、编码转换工具）SHALL 改为输入在上、输出在下的布局，两区之间 MUST 提供可拖拽分隔条调整上下高度比例；比例 SHALL 按页面持久化，并限制在 20%–80% 之间。对比类页面（JSON对比、文本对比）SHALL 保持左右并排。

#### Scenario: Resize input and output panes
- **WHEN** 用户在 Base64 工具页拖拽输入/输出之间的分隔条
- **THEN** 上下区域高度随之变化，重新进入该页面时保持上次比例

#### Scenario: Reset pane ratio
- **WHEN** 用户双击分隔条
- **THEN** 上下区域恢复各占一半

### Requirement: Main Window Minimum Size
应用主窗口 SHALL 可由用户调整大小，并 MUST 设定最小宽高（900×600），防止窗口过小导致工具页面布局错乱。

#### Scenario: Shrink the window
- **WHEN** 用户拖拽窗口边缘尝试缩小到 900×600 以下
- **THEN** 窗口停在最小尺寸，不再继续缩小

### Requirement: Toolbox Shows All Tools Without Category Filter
工具箱列表 SHALL 直接展示全部工具卡片（含工具集卡片），MUST NOT 展示分类筛选标签栏；搜索框过滤行为保持不变。

#### Scenario: Open toolbox list
- **WHEN** 用户进入工具箱列表
- **THEN** 页面不出现分类筛选标签，标题为「全部工具」，并显示全部卡片
