## ADDED Requirements

### Requirement: Ordered memory updates in one batch
系统 SHALL 按抽取结果的顺序判断写入动作，每个候选都能看到本批此前成功写入的记忆。同一偏好的连续更新 MUST 支持按写入逆序逐次撤销，即使多次修订发生在同一秒。

#### Scenario: Correct a preference within one batch
- **WHEN** 同一批候选先给出中文偏好，随后更正为英文
- **THEN** 仅英文偏好生效并可注入，撤销这次更新后恢复中文

#### Scenario: Repeat a value after an update
- **WHEN** 同一批次更正偏好后再次提交相同的新值
- **THEN** 重复值不产生额外写入或修订

#### Scenario: Undo revisions with identical timestamps
- **WHEN** 同一偏好连续从甲变为乙再变为丙，前两条修订的时间相同
- **THEN** 第一次撤销恢复乙，第二次撤销恢复甲
