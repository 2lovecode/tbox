## MODIFIED Requirements

### Requirement: Skills Route Page Operations To Tool Ids
每个已注册页面操作的 Skill MUST 给出该操作对应的工具 id，并至少包含 1 条用户问法到 `<tool_call>` 的样本。Skill MUST NOT 再把这些操作写成「Agent 不能」或「请打开页面」。

未注册的界面或演示能力（屏幕标尺、网速模拟、长耗时本地视频转码、未接通的 PDF、演示文件恢复）MUST 仍在 Skill 中说明其边界，且 MUST NOT 编造 tool_call。

#### Scenario: Escape sample calls json.escape
- **WHEN** JSON Skill 描述「把 JSON 转义」
- **THEN** 样本调用 `json.escape`，而不是 `json.format`

#### Scenario: Demo pages stay without a fake tool
- **WHEN** 用户询问网速测试或文件恢复
- **THEN** 对应 Skill 说明该能力在页面中的真实边界，且不包含 tool_call

#### Scenario: Video converter skill reflects real FFmpeg capability without fake tool call
- **WHEN** `toolbox.media.md` 被检索用于回答视频格式转换问题
- **THEN** Skill 准确说明 `/video-converter` 支持系统 FFmpeg 优先探测、内置按需集成、多格式与质量档位转换及批量队列，同时不编造 tool_call
