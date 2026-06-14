## Context

hypeye 是一个全新的桌面端项目，目标是为国内开发者提供一站式国外技术热点聚合阅读体验。项目目前处于零代码状态，仅有架构文档（`docs/architecture.md`）作为设计参考。

**约束**：
- 后端开发者主导，前端经验有限 → 前端需极简
- MVP 只做桌面端（Windows/macOS/Linux），移动端暂不考虑
- 目标站点均无法从国内直接访问 → 必须依赖代理
- 应用数据量可控（数千篇文章级别），无需分布式存储

## Goals / Non-Goals

**Goals:**
- 建立完整的"配置 → 抓取 → 分析 → 展示"核心链路
- 用户可配置代理，通过代理抓取 GitHub Trending、Hacker News 等 5 个站点
- LLM（OpenAI 兼容 API）自动总结、分类、翻译抓取内容
- 本地 SQLite 持久化所有数据

**Non-Goals:**
- 移动端支持
- 定时抓取调度（MVP 仅手动触发）
- 多 LLM API 类型（仅 OpenAI Chat Completions）
- 前端路由库（Tab 切换即可）
- i18n 多语言界面
- 用户账户/多用户系统

## Decisions

### 1. 桌面框架：Tauri v2（而非 Electron / Flutter）

**选择**：Tauri v2
**理由**：Rust 原生支持网页抓取（reqwest + scraper），后端与系统层无缝集成；包体积 ~5MB vs Electron ~150MB；内存占用显著更低。Flutter 虽有较强的移动端能力，但 MVP 不考虑移动端，且 Rust + FFI 与 Dart 交互成本高。
**替代方案**：Electron（包体积大，Node.js 抓取生态不如 Rust 高效）；Flutter（Rust FFI 复杂，桌面端成熟度不如 Tauri）。

### 2. 前端框架：Svelte 5 + Tailwind CSS（而非 React / Vue）

**选择**：Svelte 5
**理由**：后端开发者对前端不熟悉，Svelte 语法最接近原生 HTML/CSS/JS，学习成本最低（变量赋值 = UI 更新，无虚拟 DOM 概念）；编译时框架，生成代码体积小。Tailwind CSS 原子化类名免去手写 CSS 文件。
**替代方案**：React（JSX + Hooks + 状态管理库，概念过多）；Vue（SFC + Composition API，比 Svelte 概念更多）。

### 3. 页面导航：Tab 切换（无路由库）

**选择**：App.svelte 中用 `activeTab` 响应式变量控制组件显示
**理由**：4 个页面，无需引入 SvelteKit 等路由框架。零外部依赖，心智负担最小。
**替代方案**：SvelteKit 文件路由（功能过剩，引入额外复杂度）；手动 hash routing（需要自己实现路由匹配，不如 Tab 直观）。

### 4. 抓取策略：RSS 优先 + HTML 补抓

**选择**：RSS/Atom 优先解析，站点无 RSS 时降级为 HTML 抓取
**理由**：RSS 解析快、不易触发反爬、数据结构化；HTML 抓取作为兜底保证覆盖率。GH Trending 是唯一需要 HTML 抓取的 MVP 站点。
**替代方案**：全量 HTML 抓取（慢、易被 ban、维护成本高）；纯 RSS（覆盖不全）。

### 5. 站点适配器：Trait 模式

**选择**：定义 `SiteAdapter` trait（`name`、`rss_url`、`base_url`、`parse_rss`、`parse_html`），每个站点实现一个 struct
**理由**：编译时多态，零运行时开销；新增站点只需添加新 struct 并注册，不修改引擎核心代码。策略模式天然适合"不同站点不同解析逻辑"的场景。
**替代方案**：配置文件驱动解析（灵活但复杂站点（如 GH Trending）难以用配置描述）；dyn trait 动态分发（有运行时开销，此处不需要运行时切换）。

### 6. 数据库：SQLite（rusqlite + bundled）

**选择**：SQLite via rusqlite（bundled feature，编译时嵌入）
**理由**：嵌入式数据库，零配置，单文件存储，完全满足数千篇文章的规模；bundled 模式无需用户安装 SQLite。
**替代方案**：JSON 文件（并发读写不安全、查询能力弱）；PostgreSQL/MySQL（过度设计，需要额外部署）。

### 7. HTTP 客户端：reqwest

**选择**：reqwest（启用 socks feature）
**理由**：Rust 最成熟的异步 HTTP 客户端，原生支持 SOCKS5/HTTP 代理，与 tokio 无缝集成，API 简洁。
**替代方案**：ureq（同步阻塞，不适合多站点并发抓取）；hyper（底层库，使用复杂度高）。

### 8. HTML 内容提取管道

**选择**：两步管道——`scraper`（CSS 选择器提取结构化内容）→ `htmd`（HTML → Markdown）
**理由**：`scraper` 用 CSS 选择器精准提取目标区域（避免导航栏、广告等噪音），`htmd` 将提取的 HTML 转为 Markdown，Markdown 格式直接作为 LLM prompt 输入，token 效率高。
**替代方案**：直接传原始 HTML 给 LLM（token 浪费严重，含大量噪音）；`readability` 算法库（Rust 生态不成熟）。

### 9. Tauri IPC 设计

**选择**：细粒度 `#[tauri::command]`，前端通过 `invoke()` 调用
**理由**：Tauri 原生 IPC 模式，前后端通过 JSON 序列化通信。命令按领域分组（crawl、content、site、config、user_state），职责清晰。
**替代方案**：Tauri Event 系统（适合推送通知，不适合请求-响应模式）；自定义 HTTP 本地服务（增加复杂度，无必要）。

### 10. MVP 站点选择

| 站点 | 适配器类型 | 说明 |
|------|-----------|------|
| GitHub Trending | HTML | 无 RSS，需解析 trending 页面 |
| Hacker News | RSS | 官方 RSS 支持 |
| InfoQ | RSS | RSS feed 可用 |
| Google Developer Blog | RSS (Atom) | Atom feed |
| 自定义站点 | 通用 RSS/HTML | 用户输入 URL，自动检测 RSS |

## Risks / Trade-offs

| 风险 | 缓解措施 |
|------|---------|
| **站点结构变更导致适配器失效** | 每个适配器独立文件，失效不影响其他站点；后续可加抓取失败告警 |
| **GitHub Trending 反爬** | User-Agent 伪装、请求间隔控制；长期可考虑 GitHub API（需 token） |
| **LLM API 调用成本** | MVP 阶段不优化；后续可加本地小模型分级处理、缓存已分析内容 |
| **reqwest socks feature 兼容性** | socks feature 依赖系统库，部分 Linux 发行版可能需要安装 libsocks；提供 HTTP 代理作为 fallback |
| **Svelte 5 生态仍在演进** | Svelte 5 已 stable，核心功能完备；UI 复杂度低，不依赖第三方组件库 |
| **Tauri 跨平台构建复杂度** | 初期仅在开发平台（Windows）验证，CI 后续加入 macOS/Linux 构建 |

## Open Questions

- 代理密码存储是否需要加密？建议 MVP 明文存储本地 SQLite（桌面端单用户场景），后续迭代加本地加密
- LLM prompt 是否需要用户可自定义？建议 MVP 固定 prompt，后续开放自定义
- 是否需要"导出"功能（导出收藏为 Markdown/PDF）？暂不考虑，后续根据反馈决定
