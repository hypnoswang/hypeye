# content-crawling Specification

## Purpose
TBD - created by archiving change hypeye-core. Update Purpose after archive.
## Requirements
### Requirement: 手动触发抓取
系统 SHALL 支持用户手动触发一次全站抓取。

#### Scenario: 触发抓取
- **WHEN** 用户在内容流页面点击"手动抓取"按钮
- **THEN** 系统遍历所有已启用站点，开始并发抓取，UI 显示抓取进度

#### Scenario: 抓取进行中禁止重复触发
- **WHEN** 一次抓取正在进行中，用户再次点击"手动抓取"
- **THEN** 系统提示"抓取正在进行中"，不启动新的抓取任务

#### Scenario: 抓取完成
- **WHEN** 所有站点抓取完成（成功或部分失败）
- **THEN** 系统更新 UI 显示"上次抓取时间"，新内容自动出现在时间线中

### Requirement: RSS 优先抓取
系统 SHALL 对配置了 RSS 地址的站点优先使用 RSS/Atom 解析。

#### Scenario: RSS 抓取成功
- **WHEN** 站点配置了 RSS URL 且可正常访问
- **THEN** 系统解析 RSS/Atom feed，提取标题、链接、发布时间、摘要，存入数据库

#### Scenario: RSS 不可用时降级
- **WHEN** RSS URL 不可访问或返回错误
- **THEN** 系统降级为 HTML 抓取该站点的 base_url

### Requirement: HTML 抓取
系统 SHALL 对无 RSS 的站点通过 HTML 页面抓取内容。

#### Scenario: HTML 抓取 GitHub Trending
- **WHEN** 抓取 GitHub Trending 页面
- **THEN** 系统使用对应适配器解析页面，提取仓库名称、描述、star 数、语言等信息

### Requirement: 代理应用
系统 SHALL 根据站点代理规则决定是否通过代理发起抓取请求。

#### Scenario: 通过 SOCKS5 代理抓取
- **WHEN** 站点配置为使用 SOCKS5 代理
- **THEN** 所有对该站点的 HTTP 请求均通过 SOCKS5 代理发出

#### Scenario: 直连抓取
- **WHEN** 站点配置为直连
- **THEN** 所有对该站点的 HTTP 请求直连发出

### Requirement: 内容去重
系统 SHALL 对已抓取过的 URL 不重复抓取。

#### Scenario: 重复 URL 跳过
- **WHEN** 某条内容的 URL 已存在于数据库中
- **THEN** 系统跳过该条内容，不重复存储

### Requirement: 内容提取
系统 SHALL 将抓取的 HTML 内容转换为 Markdown 格式存储。

#### Scenario: HTML 转 Markdown
- **WHEN** 抓取到网页 HTML 内容
- **THEN** 系统提取正文区域 HTML，转换为 Markdown 格式，存入 `original_text` 字段

### Requirement: 抓取状态追踪
系统 SHALL 记录每次抓取的结果状态。

#### Scenario: 抓取成功
- **WHEN** 站点抓取成功
- **THEN** 系统记录抓取成功状态和抓取时间

#### Scenario: 抓取失败
- **WHEN** 某站点抓取失败（超时、代理错误、解析错误）
- **THEN** 系统记录失败状态和错误原因，不影响其他站点抓取

