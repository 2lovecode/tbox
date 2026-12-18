## Context

`toolbox-tool-suites` 已在展示层引入 `src/config/toolSuites.ts` 与壳层组件 `src/components/ToolSuiteNav.vue`，在不改动 SQLite 工具元数据、路由与 Spotlight/Agent 能力的前提下实现了「工具集卡片 + 顶部子导航切换」。本次将该机制推广至全部 37 个已注册工具，按能力大类归并，同时保留不适合合并的重功能与独立小类工具。

## Goals / Non-Goals

**Goals:**
- 将工具箱首页卡片数从 32 张收拢至 19 张（11 个大类工具集 + 8 个独立工具）。
- 成员之间通过壳层 `ToolSuiteNav` 一键切换；搜索命中特定成员时点击工具集卡片直达该成员。

**Non-Goals:**
- 不改数据库、工具 id、路由与 Rust 后端。
- 不合并页面组件实现，不改变 Spotlight、Agent 与跨工具跳转逻辑。
- 不在工具箱网格引入分类分区标题或分类筛选栏。

## Decisions

1. **11 组大类工具集划分原则**：
   - **同介质 / 同工作流聚合**：视频（格式转换 + 播放器）、图片（图片压缩 + 格式与Base64）。
   - **同领域轻量无状态/同源工具聚合**：JSON（已有）、数据格式（XML/YAML/CSV）、编码（已有）、加密与安全（哈希/国密/JWT）、文本与代码（文本处理/正则/日志分析/代码格式化）、数据库（SQL工具/数据库连接）、时间与调度（时间戳/Cron）、网络（HTTP请求/网络测速）、坐标地理（坐标距离/坐标可视化）。
2. **8 个独立工具的保留理由**：
   - **重状态 / 独立多步骤工作流 / 特殊全局交互**：
     - `密码管理器`（id 3）：有状态的本地加密账本管理，独立 CRUD 与解锁流程。
     - `PDF工具箱`（id 4）：内部已具备合并、分割、压缩、水印多标签工作流。
     - `文件恢复工具`（id 7）：磁盘扫描与恢复流程，需要大面积独立操作区。
     - `屏幕标尺`（id 5）：依赖全屏测量覆盖层与全局鼠标事件监听。
   - **独立小类（避免强行凑杂项桶）**：
     - `颜色工具`（id 28）、`二维码工具`（id 29）、`UUID工具`（id 30）、`数字工具`（id 32）。
3. **搜索态直达命中成员（`ToolboxPage.vue`）**：
   - `ToolCard` 增加可选 `matchedRoute?: string`。
   - `groupIntoSuites(tools, preserveMatchedRoute)` 在搜索结果非空时，将首次命中该套件的工具路由写入 `matchedRoute`；`openTool` 优先导航到 `tool.matchedRoute ?? tool.suite.members[0].route`。
   - 非搜索态（浏览全部工具）仍导航到 `suite.members[0].route`。
4. **与现有 `KeepAlive` 及跨页面跳转的兼容性**：
   - `VideoPlayer` 与 `NetworkSpeedTest` 位于 `src/App.vue` 的 `excludedFromCache` 中，切出页面时会正常卸载并清理流媒体服务或测速定时器，不受 `ToolSuiteNav` 影响。
   - `VideoConverter` 通过 `router.push({ path: '/video-player', query: { path } })` 打开独立播放器时，路由命中 `/video-player` 并携带 `query.path`，顶部显示视频工具集 `ToolSuiteNav`，播放逻辑不受影响。

## Risks / Trade-offs

- 聚合后部分成员名称不会直接作为独立卡片标题出现在默认首页中 → 工具集卡片描述明确涵盖主要能力，且工具箱搜索与 Spotlight 均按原工具记录检索；在工具箱搜索命中成员时点击卡片可直接进入该成员页。
