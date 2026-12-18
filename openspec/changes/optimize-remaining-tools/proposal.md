## Why

此前项目已重点优化了视频格式转换、视频播放器、JSON 对比、编码转换、国密算法、时间戳转换与 Cron 等部分工具，但其余工具仍存在三类明显短板：
1. **演示 / 模拟占位工具**：PDF 工具箱与网络测速仍使用前端 `setTimeout` / 随机数模拟，无法真实处理本地 PDF 或测试真实网络带宽；图片工具仍依赖不可靠的 `<input type="file">.path` 与手输路径。
2. **高频开发工具能力不完整**：HTTP 请求未展示响应头与 JSON 格式化，数据库工具仅做连接测试未接入已有 SQL 查询能力，文本处理丢弃了对比返回值且未开放命名/大小写/反转/统计能力，哈希工具存在假 MD5 与单算法崩溃问题，JWT 缺少签名验证与时间解读，正则与日志分析交互偏基础。
3. **深色模式与基础交互基线断层**：共享组件 `PageHeader`、`CodeEditor`、`CopyButton` 及大量早期工具页存在硬编码浅色样式、混用 `window.$toast`、缺少 `PageHeader` / `CopyButton` / 示例 / 快捷键 / `ResizableSplit`。

## What Changes

- **共享组件与通用后端**：
  - 修复 `PageHeader.vue`（支持渲染 `description` 并全面主题变量化）、`CodeEditor.vue`（移除静态 `isDark` 快照改为响应式主题变量）、`CopyButton.vue`（适配暗色主题）。
  - 在 `file_ops.rs` 新增通用 `reveal_in_folder` 命令并在 `lib.rs` 注册。
- **Rust 后端真实化升级与 Bug 修复**：
  - `pdf.rs`：基于 `lopdf 0.32` 实现真实多文件 PDF 合并、按页数/页码范围拆分、压缩、ASCII 水印添加、元信息查询与原生文件/保存对话框。
  - `network.rs`：基于 `reqwest` 实现真实三阶段测速（`speedtest_ping` / `speedtest_download` / `speedtest_upload`）。
  - `image_utils.rs` & `image.rs`：接入原生图片选图与保存对话框，修复 `base64_to_image`、`get_detailed_image_info` 与 `compress_image` 质量参数生效问题。
  - `db_tools.rs` / `crypto.rs` / `csv_utils.rs` / `xml_utils.rs`：完善 SQLite/MySQL/PostgreSQL 多行查询返回与原生选库对话框；修复真实 `sha1_hash`、无 padding Base64URL 解码并新增 `verify_jwt`；修复 `json_to_csv` 非字符串类型序列化；修复 `format_xml` 缩进格式化。
  - 同步更新 `src-tauri/skills/toolbox.media.md` 与 `toolbox.network.md`。
- **全量前端工具页面优化**：
  - 媒体与网络真实化（4 页）：`PDFToolbox.vue`、`NetworkSpeedTest.vue`、`ImageTools.vue`、`ImageCompression.vue`。
  - 高频开发工具增强（7 页）：`HttpRequest.vue`、`DatabaseTools.vue`、`TextTools.vue`、`RegexTester.vue`、`LogAnalyzer.vue`、`HashGenerator.vue`、`JwtTool.vue`。
  - 数据格式与代码转换统一升级（7 页）：`XmlTools.vue`、`YamlTools.vue`、`CsvTools.vue`、`SqlTools.vue`、`JsonToEntity.vue`、`JsonToQuery.vue`、`CodeFormatter.vue`（统一接入 `PageHeader`、`useToast`、`CopyButton`、`ResizableSplit`、示例、快捷键与暗色主题）。
  - 剩余 14 个工具页暗色主题与交互基线收口：`JsonTool.vue`、`Base64Tool.vue`、`PasswordManage.vue`、`FileRecovery.vue`（仅统一 UI 与暗色主题，保留演示数据）、`ScreenRuler.vue`、`ColorTools.vue`、`QrcodeTools.vue`、`UuidTools.vue`、`CronTools.vue`、`NumberTools.vue`、`CharsetTools.vue`、`TimestampConverter.vue`、`CoordinateTools.vue`、`CoordinateVisualizer.vue`。

## Capabilities

### Modified Capabilities

- `tool-registry`: 补齐 PDF/测速/图片真实化能力、高频开发工具增强能力，以及全量工具页面的深色主题与统一交互基线（`PageHeader`、`useToast`、`CopyButton`、`ResizableSplit`）。

## Impact

- Rust：`src-tauri/src/commands/{file_ops,pdf,network,image_utils,image,db_tools,crypto,csv_utils,xml_utils}.rs`、`src-tauri/src/lib.rs`
- Skills：`src-tauri/skills/{toolbox.media,toolbox.network}.md`
- 前端：`src/components/{PageHeader,CodeEditor,CopyButton}.vue` 及全部未优化工具页面
- Non-goals：
  - 不改动 `VideoConverter.vue`、`VideoPlayer.vue`、`JsonDiff.vue`、`EncodingTools.vue`、`GmCrypto.vue` 的既有业务逻辑。
  - `FileRecovery.vue` 保持演示扫描/恢复数据，不接入底层磁盘恢复，仅统一 UI 与深色主题。
  - 不破坏 `src-tauri/src/agent/page_tools.rs`、`registry.rs` 与 SQLite 工具 ID 契约。
