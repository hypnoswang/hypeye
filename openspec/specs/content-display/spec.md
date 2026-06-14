# content-display Specification

## Purpose
TBD - created by archiving change hypeye-core. Update Purpose after archive.
## Requirements
### Requirement: 内容时间线
系统 SHALL 以时间线形式展示已抓取的内容，按发布时间倒序排列。

#### Scenario: 查看内容流
- **WHEN** 用户切换到"内容流" Tab
- **THEN** 系统从数据库加载内容，以卡片列表形式展示，每张卡片显示：来源站点、标题、AI 摘要

#### Scenario: 下拉刷新
- **WHEN** 用户在内容流页面下拉
- **THEN** 系统重新加载最新内容，时间线滚动到顶部

### Requirement: 内容详情展开
系统 SHALL 支持用户展开内容卡片查看完整分析。

#### Scenario: 展开内容
- **WHEN** 用户点击某张内容卡片
- **THEN** 卡片展开显示：完整 AI 总结、分类标签、中文翻译、原文链接

#### Scenario: 收起内容
- **WHEN** 用户再次点击已展开的卡片
- **THEN** 卡片收起，仅显示标题和摘要

### Requirement: 原文链接跳转
系统 SHALL 提供跳转到原文的链接。

#### Scenario: 打开原文
- **WHEN** 用户在展开的内容卡片中点击"查看原文"
- **THEN** 系统调用系统默认浏览器打开原文 URL

### Requirement: 加载状态提示
系统 SHALL 在内容加载和抓取过程中显示状态提示。

#### Scenario: 抓取中
- **WHEN** 抓取正在进行
- **THEN** UI 显示加载动画和"正在抓取..."文字提示

#### Scenario: 无内容
- **WHEN** 数据库中无任何内容
- **THEN** UI 显示空状态提示："暂无内容，请先配置站点并触发抓取"

### Requirement: 分页加载
系统 SHALL 支持内容列表的分页加载。

#### Scenario: 加载更多
- **WHEN** 用户滚动到列表底部
- **THEN** 系统加载下一页内容，追加到列表末尾

