## Context

TBox 的工具页分多批建设，早期页面、中期 `src/views/tools/` 页面与近期优化页面在组件规范、主题适配、Tauri 文件对话框及后端真实度上存在明显割裂。本次在不破坏 Agent `page_tools.rs` / `registry.rs` 既有调用契约的前提下，对全部未优化工具做一次性基线拉齐与真实化升级。

## Goals / Non-Goals

**Goals:**
- 消除全量页面与共享组件的硬编码浅色样式与 `window.$toast` 遗留，统一 `PageHeader`、`useToast`、`CopyButton`、`useToolShortcuts` 与转换页 `ResizableSplit`。
- 将 `PDFToolbox`、`NetworkSpeedTest`、`ImageTools` 升级为真实可用的本地/网络工具。
- 补齐 `HttpRequest`、`DatabaseTools`、`TextTools`、`RegexTester`、`LogAnalyzer`、`HashGenerator`、`JwtTool` 的关键缺失功能与 Bug。

**Non-Goals:**
- 不改写已优化好的 `VideoConverter`、`VideoPlayer`、`JsonDiff`、`EncodingTools`、`GmCrypto`、`HardwareInfo`。
- 不实现真实底层磁盘扇区文件恢复（`FileRecovery.vue` 仅修 UI/暗色主题）。
- 不新增或修改 SQLite 工具 ID 与路由路径。

## Decisions

1. **共享组件主题化**：
   - `PageHeader.vue` 渲染可选 `description`，使用 `--surface-elevated` / `--text-primary` / `--text-secondary` / `--shell-divider`。
   - `CodeEditor.vue` 移除初始化时的 `document.documentElement.classList.contains('dark')` 静态快照，完全交由 CSS 变量随 `App.vue` 主题切换自动响应。
   - `CopyButton.vue` 使用 `color-mix` 与主题变量，兼容深浅双色背景。
2. **PDF 真实处理（`lopdf 0.32`）**：
   - 合并：通过 `renumber_objects_with` 避免对象 ID 冲突，收集各文件页面 ID，重建统一 `Pages` 与 `Catalog` 并清理过时 `Outlines`/`PageLabels`/`AcroForm`，最后 `renumber_objects` + `adjust_zero_pages` + `compress`。
   - 拆分：支持「每 N 页」与「自定义页码范围（如 `1-3, 5, 8-10`）」，通过 `delete_pages` + `prune_objects` + `renumber_objects` + `compress` 输出独立 PDF。
   - 压缩：`prune_objects` + `renumber_objects` + `compress`，返回体积对比。
   - 水印：校验可打印 ASCII 文本，为每页注入 `/F_TBOX_WM`（Helvetica Type1）与 `/GS_TBOX_WM`（ExtGState 透明度）及定位内容流。
3. **真实网络测速（`reqwest` 流式）**：
   - `speedtest_ping`：预热建连后采样 3–10 次 RTT，计算平均延迟与抖动。
   - `speedtest_download`：流式 `chunk().await` 限时读取（5MB/10MB/25MB 或自定义 URL），计算真实 Mbps。
   - `speedtest_upload`：上传指定字节负载（默认 2MB），计算真实上行 Mbps。
4. **原生对话框替代不可靠 `<input type="file">.path`**：
   - 在 `pdf.rs`、`image_utils.rs`、`db_tools.rs` 中统一使用 `tauri_plugin_dialog::DialogExt`（`spawn_blocking`）提供选文件/保存路径/选目录命令；`file_ops.rs` 提供 `reveal_in_folder`。
5. **后端 Bug 修复**：
   - `crypto.rs`：`sha1_hash` 改用 `sha1::Sha1`；`decode_base64_url` 支持无 padding；新增 `verify_jwt`。
   - `db_tools.rs`：MySQL/PostgreSQL/SQLite 统一返回 `{ columns, rows, rowCount, truncated }`（上限 1000 行）并支持 SQLite 写语句受影响行数返回。
   - `csv_utils.rs`：`json_to_csv` 兼容数字、布尔、null 与嵌套结构。
   - `xml_utils.rs`：`format_xml` 输出 2 空格缩进的格式化 XML。

## Risks / Trade-offs

- **内置 PDF 水印字体限制**：`lopdf` 仅内置标准 Type1 Helvetica 字体，不支持直接嵌入中文字体，因此在前端和后端明确校验并提示暂支持英文/数字/符号水印。
- **测速依赖外网可达性**：默认使用 `speed.cloudflare.com`，支持用户自定义测速 URL；若离线或网络受限会明确报错提示。
- **大规模样式迁移**：30+ 个 Vue 文件中存在大量局部样式，采用按批次修改 + 自动化正则审计脚本确保无遗漏 `window.$toast` 与硬编码浅色。
