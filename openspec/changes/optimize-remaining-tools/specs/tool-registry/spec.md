## ADDED Requirements

### Requirement: Real PDF Processing And Native File Dialogs
`PDFToolbox` SHALL 通过 Rust `lopdf` 真实执行 PDF 信息读取、多文件合并、按每 N 页或自定义页码范围拆分、压缩优化及文字水印添加，并使用 Tauri 原生文件/保存/目录对话框与「打开所在目录」能力，MUST NOT 使用 `setTimeout` 模拟进度或展示演示占位提示。

#### Scenario: Merge and split real PDFs
- **WHEN** 用户选择多个本地 PDF 并指定保存路径执行合并，或对多页 PDF 指定页码范围拆分
- **THEN** 系统在目标路径生成可打开的真实合并/拆分 PDF 文件，并展示真实页数与输出体积

### Requirement: Real Network Speed Measurement
`NetworkSpeedTest` SHALL 通过 Rust `reqwest` 执行真实延迟采样（Ping/Jitter）、流式下载测速与上传测速，支持自定义目标地址与测试体量，并将历史测速记录持久化到本地存储，MUST NOT 使用随机数或 `setInterval` 模拟测速。

#### Scenario: Run real speed test
- **WHEN** 用户在联网环境下点击开始测速
- **THEN** 页面依次执行 Ping、下载与上传测试，展示真实测得的延迟、抖动与 Mbps 速率并保存历史记录

### Requirement: Native Image Tooling And Quality Compression
`ImageTools` 与 `ImageCompression` SHALL 使用 `useToast` 提示、支持拖拽与原生文件选择/保存对话框（不再依赖手输路径或 `File.path`），`compress_image` MUST 实际应用传入的 JPEG `quality` 参数，`get_detailed_image_info` MUST 返回真实图片格式与文件大小。

#### Scenario: Convert image format via native picker
- **WHEN** 用户在图片工具选择图片并选择目标格式与保存路径
- **THEN** 后端成功写出对应格式图片并可一键打开所在目录

### Requirement: Enhanced Developer Debugging Tools
`HttpRequest`、`DatabaseTools`、`TextTools`、`RegexTester`、`LogAnalyzer`、`HashGenerator` 与 `JwtTool` SHALL 补齐核心交互能力与已知缺陷：
- `HttpRequest` MUST 展示响应头、响应字节数、JSON 格式化切换与本地请求历史。
- `DatabaseTools` MUST 支持 MySQL / PostgreSQL / SQLite 执行 SQL 查询并以表格展示多行结果，SQLite 支持原生选库。
- `TextTools` MUST 完整展示行级文本对比差异，并开放去重、排序/反转、命名/大小写转换与文本统计。
- `RegexTester` MUST 支持标志位切换、实时高亮匹配与正则替换。
- `LogAnalyzer` MUST 支持本地日志文件导入、重复日志与综合报告统计，并解除 20 行硬截断限制。
- `HashGenerator` MUST 使用真实 MD5 与 SHA-1 算法并支持单算法选择与大小写切换。
- `JwtTool` MUST 支持签名验证（`verify_jwt`）与时间声明（`iat`/`exp`/`nbf`）可读化及过期状态提示。

#### Scenario: Execute SQL query and inspect JWT signature
- **WHEN** 用户在数据库工具选择 SQLite 文件执行 `SELECT` 查询，或在 JWT 工具输入密钥验证 Token
- **THEN** 数据库工具以表格渲染真实列名与行数据，JWT 工具返回真实签名验证结果与过期状态

### Requirement: Unified Dark Theme And Tool Page Baseline
全部工具页面与共享组件（`PageHeader`、`CodeEditor`、`CopyButton`）SHALL 全面适配深浅色主题 CSS 变量（不得硬编码浅色背景/文字），统一使用 `PageHeader`、`useToast`、`CopyButton`（结果复制类页面），且输入→输出转换类页面（`XmlTools`、`YamlTools`、`CsvTools`、`SqlTools`、`JsonToEntity`、`CodeFormatter`）SHALL 提供 `ResizableSplit` 可调高度分栏。`FileRecovery` 在保留演示数据提示的前提下 MUST 同样完成深浅色主题统一。

#### Scenario: Switch theme across all tool pages
- **WHEN** 用户在深色模式与浅色模式间切换并访问任意工具页面
- **THEN** 页面头部、编辑器、卡片、代码块、结果区与提示框均正确跟随当前主题配色，无刺眼白底或不可读文字
