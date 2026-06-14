# site-management Specification

## Purpose
TBD - created by archiving change hypeye-core. Update Purpose after archive.
## Requirements
### Requirement: 站点列表查看
系统 SHALL 展示所有已配置的站点列表，包含站点名称、URL、启用状态。

#### Scenario: 查看站点列表
- **WHEN** 用户切换到"站点管理" Tab
- **THEN** 系统从数据库加载所有站点并以列表形式展示，每个站点显示名称、URL、启用/禁用开关

### Requirement: 添加站点
系统 SHALL 支持用户添加新抓取站点。

#### Scenario: 添加内置适配器站点
- **WHEN** 用户点击"添加站点"，选择一个内置适配器类型（如 Hacker News）
- **THEN** 系统创建该站点配置并加入站点列表，默认启用

#### Scenario: 添加自定义站点
- **WHEN** 用户点击"添加站点"，选择"自定义"，输入站点名称和 URL
- **THEN** 系统创建通用适配器站点配置，尝试自动检测 RSS，加入站点列表

### Requirement: 编辑站点
系统 SHALL 支持用户修改已有站点的配置。

#### Scenario: 修改站点信息
- **WHEN** 用户点击某站点的编辑按钮，修改显示名称或代理规则
- **THEN** 系统更新数据库中该站点的配置

### Requirement: 删除站点
系统 SHALL 支持用户删除已配置的站点。

#### Scenario: 删除站点
- **WHEN** 用户点击某站点的删除按钮并确认
- **THEN** 系统删除该站点配置及其关联的全部抓取内容

### Requirement: 站点启停
系统 SHALL 支持用户启用或禁用某个站点。

#### Scenario: 禁用站点
- **WHEN** 用户关闭某站点的启用开关
- **THEN** 该站点不参与后续抓取，但保留历史数据，列表中显示为禁用状态

#### Scenario: 重新启用站点
- **WHEN** 用户开启一个之前被禁用的站点
- **THEN** 该站点重新参与抓取

