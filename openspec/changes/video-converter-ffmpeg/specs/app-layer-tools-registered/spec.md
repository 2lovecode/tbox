## MODIFIED Requirements

### Requirement: Toolbox Page Operations Are Agent Tools
Agent 注册表 MUST 为每个工具页上有确定输入输出的操作提供工具 id。dispatch MUST 复用该操作现有的计算实现，使同一输入在页面与 Agent 得到相同结果。`side_effect` 为纯计算的操作 MUST 为 `None`。

屏幕标尺拖拽、坐标画布、图片压缩画布、网速模拟、本地长耗时视频转码（`/video-converter` 已接通真实 FFmpeg，但涉及大文件读写与长时间子进程执行）、未接通的 PDF 处理、演示用文件恢复 MUST NOT 注册为 Agent 工具。

#### Scenario: Escape uses the escape tool
- **WHEN** 用户要求把合法 JSON「转义」
- **THEN** Agent 可调用的工具是 `json.escape`，返回与页面「转义」相同的文本，而不是 `json.format` 的美化结果

#### Scenario: SHA-512 is selectable
- **WHEN** 用户要求计算文本的 SHA-512
- **THEN** `hash.digest` 接受 `algorithm=sha512` 并返回与哈希页相同的摘要

#### Scenario: Page and agent share one result
- **WHEN** 对任一新注册操作，页面与 Agent 使用同一输入
- **THEN** 两者输出一致

#### Scenario: Video converter stays page-only despite real FFmpeg integration
- **WHEN** 用户在 Agent 对话中请求转换本地视频文件格式
- **THEN** Agent 不编造视频转码 tool_call，而是引导用户前往 `/video-converter` 页面选择文件并执行转换
