# llm-analysis Specification

## Purpose
TBD - created by archiving change hypeye-core. Update Purpose after archive.
## Requirements
### Requirement: LLM API 配置
系统 SHALL 支持用户配置 OpenAI 兼容的 LLM API 参数。

#### Scenario: 配置 API 参数
- **WHEN** 用户在配置面板填写 base_url、api_key、model 名称
- **THEN** 系统保存配置到本地数据库

### Requirement: LLM 连接测试
系统 SHALL 提供 LLM API 连接测试功能。

#### Scenario: 连接测试成功
- **WHEN** 用户点击"测试 LLM 连接"按钮
- **THEN** 系统向配置的 API 地址发送一个简单请求，显示"连接成功"及模型名称

#### Scenario: 连接测试失败
- **WHEN** API key 无效或 base_url 不可达
- **THEN** 系统显示"连接失败"，并给出具体错误原因

### Requirement: 内容总结
系统 SHALL 对每条抓取内容调用 LLM 生成中文摘要。

#### Scenario: 生成摘要
- **WHEN** 一条新内容被标记为 `pending_analysis`
- **THEN** 系统调用 LLM API，传入原文 Markdown 和总结 prompt，将返回的中文摘要存入 `summary` 字段

#### Scenario: 总结失败重试
- **WHEN** LLM API 调用失败
- **THEN** 系统将状态标记为 `failed`，用户可手动重试

### Requirement: 内容分类
系统 SHALL 调用 LLM 对内容进行技术领域分类。

#### Scenario: 自动分类
- **WHEN** 系统调用 LLM 分析内容
- **THEN** LLM 返回一个分类标签（如"前端"、"后端"、"AI"、"DevOps"等），存入 `category` 字段

### Requirement: 内容翻译
系统 SHALL 调用 LLM 将外文内容翻译为中文。

#### Scenario: 翻译内容
- **WHEN** 系统调用 LLM 分析内容
- **THEN** LLM 返回内容的完整中文翻译，存入 `translation` 字段

### Requirement: 分析状态管理
系统 SHALL 追踪每条内容的 LLM 分析状态。

#### Scenario: 状态流转
- **WHEN** 新内容入库，状态为 `pending_analysis`
- **THEN** 分析开始后状态变为 `analyzing`，成功后变为 `ready`，失败后变为 `failed`

#### Scenario: 批量分析
- **WHEN** 一次抓取产生多条新内容
- **THEN** 系统逐条调用 LLM 进行分析，完成后自动更新 UI 内容流

