# user-preferences Specification

## Purpose
TBD - created by archiving change hypeye-core. Update Purpose after archive.
## Requirements
### Requirement: 收藏内容
系统 SHALL 支持用户收藏感兴趣的内容。

#### Scenario: 添加收藏
- **WHEN** 用户在内容卡片中点击收藏按钮
- **THEN** 系统将 `is_favorited` 标记为 true，按钮变为已收藏状态

#### Scenario: 取消收藏
- **WHEN** 用户再次点击已收藏内容的收藏按钮
- **THEN** 系统将 `is_favorited` 标记为 false，按钮恢复未收藏状态

#### Scenario: 查看收藏列表
- **WHEN** 用户切换到"收藏" Tab
- **THEN** 系统加载所有 `is_favorited = true` 的内容，以列表形式展示

### Requirement: 阅读状态追踪
系统 SHALL 追踪内容的已读/未读状态。

#### Scenario: 标记已读
- **WHEN** 用户展开某条内容卡片查看详情
- **THEN** 系统将 `is_read` 标记为 true，记录 `read_at` 时间，卡片视觉上区分于未读内容

#### Scenario: 未读内容标识
- **WHEN** 内容流中存在未读内容
- **THEN** 未读内容的卡片显示未读标记（如左侧蓝色竖线或加粗标题）

### Requirement: 内容保留天数
系统 SHALL 支持用户配置内容自动保留天数。

#### Scenario: 配置保留天数
- **WHEN** 用户在配置面板设置内容保留天数为 N 天
- **THEN** 系统保存该配置

#### Scenario: 自动清理过期内容
- **WHEN** 系统启动时或用户触发抓取后
- **THEN** 系统删除 `crawled_at` 超过保留天数且未被收藏的内容

#### Scenario: 收藏内容不清理
- **WHEN** 某内容已被收藏
- **THEN** 即使超过保留天数，该内容也不会被自动清理

