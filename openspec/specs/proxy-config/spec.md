# proxy-config Specification

## Purpose
TBD - created by archiving change hypeye-core. Update Purpose after archive.
## Requirements
### Requirement: 代理类型配置
系统 SHALL 支持用户配置 SOCKS5 和 HTTP 两种代理类型。

#### Scenario: 配置 SOCKS5 代理
- **WHEN** 用户在配置面板选择代理类型为 SOCKS5，填写 host、port、可选的 username/password
- **THEN** 系统保存代理配置到本地数据库，并在后续抓取中应用该代理

#### Scenario: 配置 HTTP 代理
- **WHEN** 用户在配置面板选择代理类型为 HTTP，填写 host、port、可选的 username/password
- **THEN** 系统保存代理配置到本地数据库，并在后续抓取中应用该代理

### Requirement: 代理连通性测试
系统 SHALL 提供代理连通性测试功能。

#### Scenario: 代理测试成功
- **WHEN** 用户点击"测试连接"按钮
- **THEN** 系统尝试通过代理访问一个已知可达的外部 URL，显示"连接成功"

#### Scenario: 代理测试失败
- **WHEN** 代理配置错误或代理服务不可达
- **THEN** 系统显示"连接失败"，并给出具体错误原因（超时/认证失败/地址不可达）

### Requirement: 站点级代理规则
系统 SHALL 支持为每个站点单独配置是否使用代理。

#### Scenario: 站点走代理
- **WHEN** 站点 A 配置为"使用代理"
- **THEN** 抓取站点 A 时请求经过代理

#### Scenario: 站点直连
- **WHEN** 站点 B 配置为"直连"
- **THEN** 抓取站点 B 时不使用代理

### Requirement: LLM API 代理开关
系统 SHALL 支持独立控制 LLM API 调用是否经过代理。

#### Scenario: LLM 经代理
- **WHEN** 用户开启"LLM API 使用代理"开关
- **THEN** 所有 LLM API 请求经过代理

#### Scenario: LLM 直连
- **WHEN** 用户关闭"LLM API 使用代理"开关
- **THEN** LLM API 请求直连（适用于国内可访问的 API 服务商）

