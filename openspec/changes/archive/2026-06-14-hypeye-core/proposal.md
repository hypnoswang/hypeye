## Why

国内开发者获取国外技术热点（GitHub Trending、Hacker News、InfoQ、Google Developer Blog 等）面临网络访问障碍，且信息分散在多个站点，逐一浏览效率低下。hypeye 通过代理抓取 + LLM 智能总结翻译，将分散的英文技术资讯聚合为本地可读的中文摘要流，让开发者一站式高效获取全球技术视野。

## What Changes

- 新增桌面端应用（Windows/macOS/Linux），基于 Tauri v2 + Svelte 5 构建
- 新增代理配置能力，支持 SOCKS5 和 HTTP 代理，按站点/LLM 粒度控制是否走代理
- 新增站点配置管理，支持内置站点适配器（GitHub Trending、Hacker News、InfoQ、Google Developer Blog）和用户自定义站点
- 新增内容抓取引擎，采用 RSS 优先 + 全文补抓策略
- 新增 LLM 接入能力（MVP：OpenAI Chat Completions 兼容 API），对抓取内容进行总结、分类、翻译
- 新增本地 SQLite 存储，持久化站点配置、抓取内容、用户状态
- 新增内容展示前端，以时间线卡片形式呈现，支持原文链接跳转
- 新增用户偏好管理：收藏、阅读/未读状态追踪、内容保留天数配置

## Capabilities

### New Capabilities

- `proxy-config`: 代理配置管理——用户配置 SOCKS5/HTTP 代理地址，定义代理应用规则（哪些站点走代理、LLM API 是否经代理）
- `site-management`: 站点配置管理——增删改内置/自定义站点，管理站点启停状态和适配器类型
- `content-crawling`: 内容抓取引擎——RSS 优先 + HTML 补抓，支持多站点并发抓取，站点适配器插件化
- `llm-analysis`: LLM 内容分析——对接 OpenAI Chat Completions API，对抓取内容自动总结、分类、翻译为中文
- `content-display`: 内容展示——时间线卡片流，标题 + AI 摘要展示，展开查看详情，原文链接跳转
- `user-preferences`: 用户偏好管理——收藏内容，追踪阅读状态，配置内容保留天数自动清理

### Modified Capabilities

<!-- 全新项目，无已有 specs -->

## Impact

- 新增完整项目 `hypeye/`，包含 Rust 后端 (`src-tauri/`) 和 Svelte 前端 (`src/`)
- 引入依赖：Tauri v2, Svelte 5, Tailwind CSS, reqwest, scraper, feed-rs, htmd, rusqlite, tokio
- 无 breaking changes（全新项目）
