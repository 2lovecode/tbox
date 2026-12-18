## 1. OpenSpec 与共享基建

- [x] 1.1 创建 `openspec/changes/optimize-remaining-tools/`（`proposal.md`、`design.md`、`specs/tool-registry/spec.md`、`tasks.md`）
- [x] 1.2 修复共享组件 `PageHeader.vue`（渲染 `description` + 主题变量）、`CodeEditor.vue`（移除静态 `isDark` 快照改主题变量）、`CopyButton.vue`（适配暗色主题）
- [x] 1.3 在 `src-tauri/src/commands/file_ops.rs` 新增 `reveal_in_folder` 并注册到 `src-tauri/src/lib.rs`

## 2. Rust 后端真实化升级与 Bug 修复

- [x] 2.1 重写 `pdf.rs` 为基于 `lopdf 0.32` 的真实合并、拆分（按页数/范围）、压缩、ASCII 水印与原生对话框
- [x] 2.2 在 `network.rs` 新增基于 `reqwest` 的真实 `speedtest_ping`、`speedtest_download`、`speedtest_upload`
- [x] 2.3 修复 `image_utils.rs`（`base64_to_image`、`get_detailed_image_info`、原生选图/保存对话框）与 `image.rs`（`compress_image` 真实质量编码）
- [x] 2.4 修复 `db_tools.rs`（多行多类型查询 + `pick_sqlite_file`）、`crypto.rs`（真实 `sha1_hash`、URL-safe Base64 解码、`verify_jwt`）、`csv_utils.rs`（非字符串字段序列化）、`xml_utils.rs`（缩进格式化）
- [x] 2.5 注册全部新增命令到 `lib.rs`，同步 `toolbox.media.md` / `toolbox.network.md`，补充单元测试并跑通 `cargo test --manifest-path src-tauri/Cargo.toml --lib commands::` 与 `cargo check`

## 3. 媒体与网络真实化页面（前端）

- [x] 3.1 升级 `PDFToolbox.vue` 接入真实 PDF 操作与原生对话框，移除模拟进度与演示提示
- [x] 3.2 升级 `NetworkSpeedTest.vue` 接入真实三阶段测速与持久化历史记录，移除随机数模拟
- [x] 3.3 升级 `ImageTools.vue`（5 个完整标签页 + 原生选图/保存）与 `ImageCompression.vue`（`useToast` + 格式选项 + 拖拽 + 暗色主题）

## 4. 高频开发调试工具增强（前端）

- [x] 4.1 升级 `HttpRequest.vue`（Query 参数同步、Header 预设、JSON 格式化、响应头展示与历史记录）
- [x] 4.2 升级 `DatabaseTools.vue`（SQLite 原生选库 + 三库 SQL 查询执行与表格结果展示）
- [x] 4.3 升级 `TextTools.vue`（修复对比结果渲染 + 5 个完整标签页 + `ResizableSplit`）
- [x] 4.4 升级 `RegexTester.vue`（标志位切换、高亮预览、正则替换）与 `LogAnalyzer.vue`（文件导入、重复日志/报告、解除 20 行截断）
- [x] 4.5 升级 `HashGenerator.vue`（真实后端哈希 + 大小写切换 + 暗色主题）与 `JwtTool.vue`（签名验证 + 时间声明解析 + `PageHeader`）

## 5. 数据格式与代码转换工具统一升级

- [x] 5.1 统一升级 `XmlTools.vue`、`YamlTools.vue`、`CsvTools.vue`、`SqlTools.vue`、`JsonToEntity.vue`、`JsonToQuery.vue`、`CodeFormatter.vue`（`PageHeader`、`useToast`、`CopyButton`、示例、快捷键、`ResizableSplit`、暗色主题）

## 6. 剩余 14 个工具页面暗色主题与交互基线收口

- [x] 6.1 批次 6A：`JsonTool.vue`、`Base64Tool.vue`、`PasswordManage.vue`、`FileRecovery.vue`、`ScreenRuler.vue`
- [x] 6.2 批次 6B：`ColorTools.vue`、`QrcodeTools.vue`、`UuidTools.vue`、`CronTools.vue`、`NumberTools.vue`
- [x] 6.3 批次 6C：`CharsetTools.vue`、`TimestampConverter.vue`、`CoordinateTools.vue`、`CoordinateVisualizer.vue`

## 7. 全量验证与收口

- [x] 7.1 `cargo test --manifest-path src-tauri/Cargo.toml --lib commands::` 与 `cargo check` 通过
- [x] 7.2 `pnpm build`（`vue-tsc --noEmit && vite build`）通过
- [x] 7.3 全量工具自动化扫描确认 `$toast` 清零、`PageHeader`/顶栏全覆盖、硬编码浅色清零
