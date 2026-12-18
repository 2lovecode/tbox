## ADDED Requirements

### Requirement: Toolbox Groups Related Tools Into Category Suites
工具箱列表 SHALL 按大类将同类工具在展示层聚合为以下 11 个工具集卡片，成员工具 MUST NOT 再以独立卡片出现在工具箱列表中：
- **视频工具集**（`video`）：id `2`（视频格式转换）、id `37`（视频播放器）
- **图片工具集**（`image`）：id `1`（图片压缩工具）、id `25`（图片工具）
- **JSON工具集**（`json`）：id `9`（JSON处理工具）、id `12`（JSON转实体类）、id `13`（JSON对比工具）、id `34`（JSON转Query参数）
- **数据格式工具集**（`data-format`）：id `20`（XML工具）、id `21`（YAML工具）、id `26`（CSV工具）
- **编码工具集**（`encoding`）：id `19`（编码转换工具）、id `10`（Base64工具）、id `33`（字符编码工具）
- **加密与安全工具集**（`crypto`）：id `11`（哈希生成器）、id `22`（国密算法工具）、id `14`（JWT工具）
- **文本与代码工具集**（`text-code`）：id `18`（文本处理工具）、id `15`（正则表达式测试）、id `27`（日志分析工具）、id `6`（代码格式化）
- **数据库工具集**（`database`）：id `23`（SQL工具）、id `24`（数据库工具）
- **时间与调度工具集**（`time`）：id `16`（时间戳转换）、id `31`（Cron工具）
- **网络工具集**（`network`）：id `17`（HTTP请求工具）、id `8`（网络测速）
- **坐标地理工具集**（`geo`）：id `35`（坐标距离计算）、id `36`（坐标可视化）

聚合 MUST 仅发生在前端展示层，SQLite 工具注册元数据（id、名称、分类、标签）以及工具箱扁平卡片网格（无分类筛选栏）保持不变。

#### Scenario: Toolbox renders 11 suite cards without member duplicates
- **WHEN** 用户进入工具箱默认列表
- **THEN** 页面显示上述 11 张工具集卡片，不显示这 29 个成员工具的独立卡片

### Requirement: Complex Or Standalone Tools Remain Independent Cards
以下 8 个功能复杂、具备独立多步骤工作流/特殊全局交互或属于独立小类的工具 MUST 保持以独立卡片展示在工具箱列表中，不强行合并进工具集：
- id `3`（密码管理器）、id `4`（PDF工具箱）、id `5`（屏幕标尺）、id `7`（文件恢复工具）
- id `28`（颜色工具）、id `29`（二维码工具）、id `30`（UUID工具）、id `32`（数字工具）

#### Scenario: Toolbox renders 19 total cards
- **WHEN** 全部 37 个已注册工具加载完成且未处于搜索状态
- **THEN** 工具箱列表共展示 19 张卡片（11 张工具集卡片 + 8 张独立工具卡片）

### Requirement: Category Suite Navigation And Direct Search Routing
属于上述 11 个工具集的任意成员页面 SHALL 在壳层顶部展示 `ToolSuiteNav` 并支持在成员原有路由间切换；各成员原有路由、Spotlight 直达、Agent 工具调用以及页面内跨工具跳转（例如从 `/video-converter` 跳转 `/video-player?path=...`）MUST 保持可用。当用户在工具箱搜索框输入关键词并命中某个工具集成员时，点击该工具集卡片 SHALL 直接打开命中的成员路由；非搜索态点击工具集卡片 SHALL 打开该工具集首个成员路由。

#### Scenario: Search matches a suite member and opens it directly
- **WHEN** 用户在工具箱搜索框输入「视频播放器」并点击命中的「视频工具集」卡片
- **THEN** 路由直接切换到 `/video-player`，且页面顶部显示「视频工具集」子导航

#### Scenario: Switch between video suite members via suite nav
- **WHEN** 用户位于 `/video-converter` 并点击顶部子导航中的「视频播放器」
- **THEN** 路由切换到 `/video-player`，子导航高亮「视频播放器」
