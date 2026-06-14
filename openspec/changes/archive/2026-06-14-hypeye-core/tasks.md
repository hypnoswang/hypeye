## 1. 项目脚手架

- [x] 1.1 初始化 Tauri v2 + Svelte 5 项目（配置 package.json、vite.config.ts、Cargo.toml、tauri.conf.json 等）
- [x] 1.2 配置 Tailwind CSS v4（安装 `tailwindcss` + `@tailwindcss/vite`，创建 `src/app.css`，更新 `vite.config.ts`）
- [x] 1.3 创建基础 `App.svelte`：Tab 切换框架（内容流/站点管理/配置/收藏）
- [x] 1.4 验证 Tauri IPC 通信：前端 `invoke("greet")` → Rust 返回 "Hello, hypeye! From Rust backend."

## 2. 数据库层

- [x] 2.1 定义数据模型（`sites`、`contents`、`user_state`、`configs` 四张表，参考 architecture.md 第 4 节）
- [x] 2.2 实现数据库初始化与自动建表（`db::migrations`，首次启动时创建表结构 + WAL + FK）
- [x] 2.3 实现 CRUD 操作（`db::queries`，封装 `rusqlite` 调用，返回 `Result<T>`）
- [x] 2.4 编写数据库层单元测试（12 tests, all pass）

## 3. 代理与配置管理

- [x] 3.1 实现代理配置读写（`config` 模块，CRUD proxy_config 到 `configs` 表，JSON 序列化）
- [x] 3.2 实现 LLM 配置读写（base_url、api_key、model 存储到 `configs` 表，JSON 序列化）
- [x] 3.3 实现 `test_proxy` IPC 命令：用配置的代理访问一个已知 URL，返回连通性结果（含延迟）
- [x] 3.4 实现 `test_llm_connection` IPC 命令：向 LLM API 发送 ping 请求验证连通性

## 4. 抓取引擎核心

- [x] 4.1 定义 `SiteAdapter` trait（`name`、`display_name`、`base_url`、`rss_url`、`parse_rss`、`parse_html`）
- [x] 4.2 实现代理支持的 HTTP 客户端（`fetcher` 模块，封装 `reqwest`，根据站点代理规则选择直连或代理）
- [x] 4.3 实现 HTML → Markdown 转换（`extractor` 模块，使用 `htmd`）
- [x] 4.4 实现通用 RSS 适配器（`generic` 适配器，解析 RSS 2.0 / Atom feed）— 3 tests
- [x] 4.5 实现 Hacker News 适配器（基于 hnrss.org RSS，委托 GenericAdapter）
- [x] 4.6 实现 InfoQ 适配器（基于 feed.infoq.com RSS，委托 GenericAdapter）
- [x] 4.7 实现 Google Developer Blog 适配器（基于 Atom feed，委托 GenericAdapter）
- [x] 4.8 实现 GitHub Trending 适配器（HTML 抓取 trending 页面，`scraper` CSS 选择器提取仓库信息）
- [x] 4.9 实现抓取引擎调度（`engine` 模块，遍历已启用站点，并发抓取，内容去重，写入数据库）
- [x] 4.10 实现 `trigger_crawl` IPC 命令：接收前端触发，执行全站抓取，返回结果摘要
- [x] 4.11 实现 `get_crawl_status` IPC 命令：返回当前抓取进度

## 5. LLM 客户端

- [x] 5.1 实现 OpenAI Chat Completions 客户端（`llm::openai`，`ChatCompletionClient`，`chat()` 方法）— 2 tests
- [x] 5.2 实现分析 prompt 模板（一次调用返回 summary + category + translation JSON）— `llm::prompts`
- [x] 5.3 实现备用摘要 prompt 模板（summary-only 模式）
- [x] 5.4 实现分析流水线（`trigger_analysis` Tauri 命令：取 pending → 逐条调用 LLM → 更新 summary/category/translation/ai_status）
- [x] 5.5 实现分析失败重试逻辑（`retry_analysis` Tauri 命令：按 content_ids 重新分析失败内容）

## 6. 站点管理 IPC

- [x] 6.1 实现 `list_sites` IPC 命令：返回所有站点
- [x] 6.2 实现 `add_site` IPC 命令：创建新站点（内置适配器 + 自定义站点），自动检测 RSS
- [x] 6.3 实现 `update_site` IPC 命令：修改站点配置
- [x] 6.4 实现 `delete_site` IPC 命令：删除站点及关联内容（含 user_state 级联清理）

## 7. 内容管理 IPC

- [x] 7.1 实现 `get_contents` IPC 命令：分页返回内容列表，支持 favorites_only/ai_status/site_id 筛选，返回 ContentWithState
- [x] 7.2 实现 `get_content_detail` IPC 命令：返回单条内容的完整信息 + 用户状态
- [x] 7.3 实现 `mark_read` IPC 命令：标记内容已读/未读，记录 read_at
- [x] 7.4 实现 `mark_favorite` IPC 命令：切换收藏状态
- [x] 7.5 实现 `delete_old_contents` IPC 命令：清理过期内容（保留收藏）

## 8. 前端页面

- [x] 8.1 实现 `ContentFeed.svelte`：无限滚动时间线，分页加载，爬取状态轮询，分类筛选，空/加载/错误状态
- [x] 8.2 实现 `ContentCard.svelte`：内容卡片组件，标题+摘要+展开/收起+收藏+原文跳转+已读标记+AI状态徽章
- [x] 8.3 实现 `SiteManager.svelte`：站点列表管理，添加/编辑/删除/启停，站点表单弹窗集成
- [x] 8.4 实现 `SiteForm.svelte`：站点配置表单弹窗（适配器类型/名称/地址/代理/启停）
- [x] 8.5 实现 `ConfigPanel.svelte`：配置面板容器（代理/LLM 子Tab切换）
- [x] 8.6 实现 `ProxyForm.svelte` + `LLMConfig.svelte`：代理和 LLM 配置表单子组件，含保存和测试连接按钮
- [x] 8.7 实现 `Favorites.svelte`：收藏列表页，复用 ContentCard 组件
- [x] 8.8 封装前端 API 层（`lib/api.ts`，封装 `invoke()` 调用，完整 TypeScript 类型定义）

## 9. 内容清理与用户偏好

- [x] 9.1 实现内容保留天数配置读写（`get_retention_days`/`set_retention_days` Tauri 命令，`configs` 表）
- [x] 9.2 实现过期内容自动清理（启动时 + 每次抓取完成后，删除超过保留天数且未收藏的内容）
- [x] 9.3 实现未读内容视觉区分（左侧蓝色竖线 `border-blue-500`）

## 10. 集成与验证

- [x] 10.1 端到端测试：配置代理 → 添加站点 → 触发抓取 → LLM 分析 → 内容展示 → 收藏 → 原文跳转（已验证 ✅）
- [ ] 10.2 异常场景测试：代理不可达、LLM API 不可用、站点结构变更导致的解析失败（后续手动验证）
- [x] 10.3 性能验证：5 个站点并发抓取 + LLM 分析总耗时 < 60 秒（已验证 ✅）
- [x] 10.4 Windows 平台构建验证（`npm run tauri build`）— .exe 产物正常，仅 NSIS 安装包因 GitHub NSIS 下载超时失败
