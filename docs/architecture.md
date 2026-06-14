# hypeye 技术架构文档

> **项目定位**：桌面端技术热点聚合工具，帮助用户通过代理抓取国外技术网站内容，利用 LLM 总结、归类、翻译后呈现。

---

## 1. 核心需求

### 1.1 运营能力
- 用户可配置固定站点和主题进行内容抓取
- 支持手动触发抓取，后续支持定时调度（每天/每周/每月）

### 1.2 代理接入
- 支持 SOCKS5 和 HTTP 代理
- 可指定哪些站点走代理、哪些直连
- 可指定 LLM API 是否经代理

### 1.3 LLM 接入
- MVP 阶段：支持 OpenAI Chat Completions 兼容 API
- 配置项：base_url、api_key、model
- 后续迭代：扩展 Anthropic API 等类型

### 1.4 内容抓取
- 策略：**RSS 优先 + 全文补抓**
  - 站点有 RSS/Atom → 优先解析，高效且不易被 ban
  - 无 RSS → 降级为 HTML 抓取
- 每个站点实现独立适配器，处理不同的页面结构

### 1.5 内容分析
- LLM 总结：提取核心要点
- LLM 分类：自动归类到技术领域
- LLM 翻译：将外文内容翻译为中文

### 1.6 内容展示
- 以时间线形式展示内容流
- 显示标题 + AI 总结摘要
- 点击可查看完整分析和原文链接

### 1.7 内容管理
- 收藏感兴趣的内容
- 追踪阅读/未读状态
- 配置内容保留天数，自动清理过期数据
- 本地数据库存储（SQLite）

### 1.8 范围边界
| MVP | 后续迭代 |
|-----|---------|
| 桌面端（Windows/macOS/Linux） | 移动端 |
| 5 个站点适配器 | 扩展更多站点 |
| 手动触发抓取 | 定时调度（Cron） |
| OpenAI Chat Completions | Anthropic API、其他 LLM |
| 基础内容展示 | 收藏、阅读历史、内容过期 |
| 全局代理配置 | 按站点/按 LLM 细粒度代理规则 |

---

## 2. 技术栈

| 层 | 技术 | 理由 |
|---|---|---|
| 桌面框架 | **Tauri v2** | Rust 原生，包体积小（~5MB），内存占用低 |
| 前端 | **Svelte 5 + Vite** | 学习曲线最低，语法接近原生 HTML |
| 样式 | **Tailwind CSS** | 原子化类名，无需手写 CSS 文件 |
| 网页抓取 | **reqwest** + **scraper** | Rust 最成熟的 HTTP 客户端 + HTML 解析器 |
| RSS 解析 | **feed-rs** | 支持 RSS 2.0 / Atom |
| HTML→Markdown | **htmd** | 轻量，转换结果可直接喂给 LLM |
| 调度 | **tokio-cron-scheduler** | 支持标准 cron 表达式 |
| 数据库 | **rusqlite** | 零配置，嵌入式，完全够用 |
| 代理 | reqwest 原生支持 | SOCKS5 / HTTP 代理开箱即用 |
| LLM | reqwest 直接调用 REST API | OpenAI API 为标准 REST，无需额外 SDK |

> **全部在 Rust 生态内**，无额外的语言或运行时依赖。

---

## 3. 系统架构

```
┌─────────────────────────────────────────────────────────────────┐
│                    Svelte 前端 (Desktop)                         │
│                                                                 │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐       │
│  │ 内容流    │  │ 站点管理  │  │ 配置面板  │  │ 收藏夹    │       │
│  │ (时间线)  │  │ (增删改)  │  │ (代理+LLM)│  │          │       │
│  └──────────┘  └──────────┘  └──────────┘  └──────────┘       │
│                                                                 │
│            Tauri IPC (invoke → Rust command)                     │
├─────────────────────────────────────────────────────────────────┤
│                        Rust 后端                                 │
│                                                                 │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │               调度引擎 (手动触发 / Cron 定时)              │   │
│  └──────────────────────────┬──────────────────────────────┘   │
│                             │                                   │
│  ┌──────────────────────────┼──────────────────────────────┐   │
│  │                     抓取引擎                              │   │
│  │                                                          │   │
│  │  ┌─────────┐   ┌─────────┐   ┌─────────────────┐        │   │
│  │  │RSS 适配器│   │HTML 适配器│   │  代理决策器      │        │   │
│  │  └────┬────┘   └────┬────┘   │  · SOCKS5        │        │   │
│  │       └──────┬──────┘        │  · HTTP Proxy    │        │   │
│  │              ▼               └─────────────────┘        │   │
│  │       ┌──────────┐                                      │   │
│  │       │ 内容提取   │                                      │   │
│  │       │ HTML→MD  │                                      │   │
│  │       └──────────┘                                      │   │
│  └──────────────────────────┬──────────────────────────────┘   │
│                             │                                   │
│  ┌──────────────────────────┼──────────────────────────────┐   │
│  │              LLM 客户端                                   │   │
│  │    · OpenAI Chat Completions API                         │   │
│  │    · 总结 → 分类 → 翻译                                   │   │
│  └──────────────────────────┬──────────────────────────────┘   │
│                             │                                   │
│  ┌──────────────────────────┴──────────────────────────────┐   │
│  │                  SQLite (rusqlite)                        │   │
│  │  sites | contents | user_state | configs                 │   │
│  └─────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
```

### 3.1 抓取流程

```
调度器触发
    │
    ▼
遍历已启用的站点
    │
    ├─→ 站点有 RSS? ──YES──→ feed-rs 解析 ──→ 提取条目列表
    │                                          │
    └─→ 无 RSS ──→ reqwest 抓取 HTML ──→ scraper 提取内容
                                               │
                                               ▼
                                    代理决策器（per-site 代理规则）
                                               │
                                               ▼
                                    HTML → Markdown (htmd)
                                               │
                                               ▼
                                    存入 SQLite（状态: pending_analysis）
                                               │
                                               ▼
                                    LLM 分析队列 ──→ 总结 + 分类 + 翻译
                                               │
                                               ▼
                                    更新 SQLite（状态: ready）
                                               │
                                               ▼
                                    前端通过 IPC 获取最新内容
```

### 3.2 站点适配器模式

```rust
trait SiteAdapter {
    /// 站点唯一标识
    fn name(&self) -> &str;

    /// 站点名称（展示用）
    fn display_name(&self) -> &str;

    /// RSS 订阅地址（可选）
    fn rss_url(&self) -> Option<&str>;

    /// HTML 抓取目标 URL
    fn base_url(&self) -> &str;

    /// 从 RSS 解析条目列表
    fn parse_rss(&self, feed: &[u8]) -> Vec<ContentItem>;

    /// 从 HTML 页面提取内容
    fn parse_html(&self, html: &str) -> Vec<ContentItem>;
}
```

**MVP 站点适配器清单**：

| 站点 | RSS 支持 | 说明 |
|------|---------|------|
| GitHub Trending | ❌ | HTML 抓取 trending 页面 |
| Hacker News | ✅ | 有官方 RSS |
| InfoQ | ✅ | 有 RSS feed |
| Google Developer Blog | ✅ | 有 Atom feed |
| 用户自定义站点 | 根据配置 | 通用 RSS + HTML 适配器 |

---

## 4. 数据模型

```
┌──────────────┐     ┌──────────────┐     ┌──────────────┐
│   sites       │     │  contents     │     │  user_state   │
├──────────────┤     ├──────────────┤     ├──────────────┤
│ id (PK)      │────→│ site_id (FK) │     │ content_id    │
│ name         │     │ title        │←───→│ is_read       │
│ display_name │     │ url          │     │ is_favorited  │
│ base_url     │     │ original_text│     │ read_at       │
│ adapter_type │     │ summary      │     │ tags (用户标签)│
│ proxy_rule   │     │ category     │     └──────────────┘
│ enabled      │     │ translation  │
│ created_at   │     │ author       │     ┌──────────────┐
└──────────────┘     │ published_at │     │   configs     │
                     │ crawled_at   │     ├──────────────┤
┌──────────────┐     │ ai_status    │     │ key (PK)     │
│  proxy_config │     │ raw_html     │     │ value        │
├──────────────┤     └──────────────┘     │ updated_at   │
│ id (PK)      │                          └──────────────┘
│ proxy_type   │     (socks5 / http)
│ host         │
│ port         │
│ username     │
│ password     │
│ is_default   │
└──────────────┘

configs 存储: llm_base_url, llm_api_key, llm_model, 
              content_retention_days, proxy_rules 等
```

### 4.1 ai_status 状态流转

```
pending_analysis ──→ analyzing ──→ ready
                         │
                         └──→ failed (LLM 调用失败，可重试)
```

---

## 5. 前端页面结构

```
┌─────────────────────────────────────────────────┐
│  [Logo] hypeye   站点管理 │ 配置 │ 收藏          │
├─────────────────────────────────────────────────┤
│                                                 │
│  ┌─────────────────────────────────────────┐   │
│  │  🔄 手动抓取           上次抓取: 2小时前   │   │
│  └─────────────────────────────────────────┘   │
│                                                 │
│  ┌─────────────────────────────────────────┐   │
│  │  📰 内容时间线                            │   │
│  │                                         │   │
│  │  ┌──────────────────────────────────┐   │   │
│  │  │ [GitHub]                         │   │   │
│  │  │ 标题: xxx/yyy - A new ...        │   │   │
│  │  │ 摘要: 这是一个关于...的框架，     │   │   │
│  │  │       主要特点是...              │   │   │
│  │  │                          [展开]   │   │   │
│  │  └──────────────────────────────────┘   │   │
│  │                                         │   │
│  │  ┌──────────────────────────────────┐   │   │
│  │  │ [Hacker News]                    │   │   │
│  │  │ 标题: Show HN: A new ...         │   │   │
│  │  │ 摘要: 作者介绍了一个...           │   │   │
│  │  │                          [展开]   │   │   │
│  │  └──────────────────────────────────┘   │   │
│  │                                         │   │
│  │  ...                                    │   │
│  └─────────────────────────────────────────┘   │
│                                                 │
└─────────────────────────────────────────────────┘
```

### 5.1 页面导航

MVP 阶段不使用路由库，直接在 App.svelte 中用 Tab 切换：

```
┌─────────────────────────────────────────────────┐
│  [内容流]   [站点管理]   [配置]   [收藏]         │
├─────────────────────────────────────────────────┤
│                                                 │
│            当前 Tab 对应的组件内容                │
│                                                 │
└─────────────────────────────────────────────────┘
```

用一个响应式变量 `activeTab` 控制显示哪个组件，零外部依赖。

| Tab | 组件 | 功能 |
|-----|------|------|
| **内容流** | ContentFeed | 时间线展示，下拉刷新，展开/收起 |
| **站点管理** | SiteManager | 增删改站点，启停用，配置适配器 |
| **配置面板** | ConfigPanel | 代理配置、LLM API 配置、保留天数 |
| **收藏夹** | Favorites | 已收藏内容列表 |

---

## 6. Tauri IPC 命令设计

```rust
// === 抓取相关 ===
#[tauri::command]
async fn trigger_crawl(state: State<AppState>) -> Result<CrawlResult, String>;

#[tauri::command]
async fn get_crawl_status(state: State<AppState>) -> Result<CrawlStatus, String>;

// === 内容相关 ===
#[tauri::command]
async fn get_contents(
    state: State<AppState>,
    page: u32,
    page_size: u32,
) -> Result<PaginatedContents, String>;

#[tauri::command]
async fn get_content_detail(
    state: State<AppState>,
    id: i64,
) -> Result<ContentDetail, String>;

// === 站点管理 ===
#[tauri::command]
async fn list_sites(state: State<AppState>) -> Result<Vec<Site>, String>;

#[tauri::command]
async fn add_site(state: State<AppState>, site: NewSite) -> Result<Site, String>;

#[tauri::command]
async fn update_site(state: State<AppState>, site: Site) -> Result<(), String>;

#[tauri::command]
async fn delete_site(state: State<AppState>, id: i64) -> Result<(), String>;

// === 配置相关 ===
#[tauri::command]
async fn get_config(state: State<AppState>) -> Result<AppConfig, String>;

#[tauri::command]
async fn update_config(state: State<AppState>, config: AppConfig) -> Result<(), String>;

#[tauri::command]
async fn test_proxy(state: State<AppState>, config: ProxyConfig) -> Result<bool, String>;

#[tauri::command]
async fn test_llm_connection(state: State<AppState>) -> Result<bool, String>;

// === 用户状态 ===
#[tauri::command]
async fn mark_read(state: State<AppState>, content_id: i64) -> Result<(), String>;

#[tauri::command]
async fn toggle_favorite(state: State<AppState>, content_id: i64) -> Result<bool, String>;

#[tauri::command]
async fn get_favorites(state: State<AppState>) -> Result<Vec<Content>, String>;
```

---

## 7. 项目结构 (预期)

```
hypeye/
├── src-tauri/                  # Rust 后端
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   └── src/
│       ├── main.rs             # 入口，Tauri 初始化
│       ├── lib.rs              # 模块导出
│       ├── commands/           # Tauri 命令
│       │   ├── mod.rs
│       │   ├── crawl.rs
│       │   ├── content.rs
│       │   ├── site.rs
│       │   ├── config.rs
│       │   └── user_state.rs
│       ├── crawler/            # 抓取引擎
│       │   ├── mod.rs
│       │   ├── engine.rs       # 抓取调度
│       │   ├── adapter.rs      # SiteAdapter trait
│       │   ├── adapters/       # 站点适配器实现
│       │   │   ├── mod.rs
│       │   │   ├── github_trending.rs
│       │   │   ├── hacker_news.rs
│       │   │   ├── infoq.rs
│       │   │   ├── google_dev.rs
│       │   │   └── generic.rs  # 通用 RSS/HTML 适配器
│       │   ├── fetcher.rs      # HTTP 请求封装 (代理支持)
│       │   └── extractor.rs    # HTML → Markdown
│       ├── llm/                # LLM 客户端
│       │   ├── mod.rs
│       │   └── openai.rs       # OpenAI Chat Completions
│       ├── db/                 # 数据库层
│       │   ├── mod.rs
│       │   ├── models.rs       # 数据模型
│       │   ├── migrations.rs   # 表结构迁移
│       │   └── queries.rs      # CRUD 操作
│       └── config/             # 配置管理
│           └── mod.rs
├── src/                        # Svelte 前端
│   ├── App.svelte              # 主组件 (Tab 切换)
│   ├── main.ts
│   ├── lib/
│   │   ├── api.ts              # Tauri invoke 封装
│   │   ├── stores/             # Svelte stores (状态管理)
│   │   │   ├── contents.ts
│   │   │   ├── sites.ts
│   │   │   └── config.ts
│   │   ├── components/         # Tab 页面组件
│   │   │   ├── ContentFeed.svelte
│   │   │   ├── SiteManager.svelte
│   │   │   ├── ConfigPanel.svelte
│   │   │   └── Favorites.svelte
│   │   └── ui/                 # 通用 UI 组件
│   │       ├── ContentCard.svelte
│   │       ├── SiteForm.svelte
│   │       ├── ProxyForm.svelte
│   │       └── LLMConfig.svelte
├── docs/
│   └── architecture.md         # 本文档
├── openspec/                   # OpenSpec 工作流
│   ├── config.yaml
│   ├── changes/
│   └── specs/
└── package.json                # 前端依赖 (Svelte, Tailwind, Tauri API)
```

---

## 8. 关键依赖版本 (预期)

### Rust (src-tauri/Cargo.toml)

```toml
[dependencies]
tauri = { version = "2", features = ["protocol-asset"] }
tauri-plugin-shell = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
reqwest = { version = "0.12", features = ["socks"] }
scraper = "0.20"
feed-rs = "2"
htmd = "0.1"
rusqlite = { version = "0.31", features = ["bundled"] }
tokio = { version = "1", features = ["full"] }
tokio-cron-scheduler = "0.11"
chrono = { version = "0.4", features = ["serde"] }
uuid = { version = "1", features = ["v4"] }
thiserror = "1"
```

### 前端 (package.json)

```json
{
  "dependencies": {
    "@tauri-apps/api": "^2",
    "@tauri-apps/plugin-shell": "^2"
  },
  "devDependencies": {
    "@sveltejs/vite-plugin-svelte": "^4",
    "svelte": "^5",
    "@tailwindcss/vite": "^4",
    "tailwindcss": "^4",
    "vite": "^6",
    "typescript": "^5",
    "@tauri-apps/cli": "^2"
  }
}
```

---

## 9. MVP 开发路线

```
Phase 1 — 核心链路
├── 1.1 项目脚手架搭建
│   ├── Tauri v2 + Svelte 5 + Vite 初始化
│   ├── Tailwind CSS 配置
│   └── 基础 Tauri IPC 测试
├── 1.2 数据库层
│   ├── SQLite 表结构设计与创建
│   └── 基础 CRUD 操作
├── 1.3 抓取引擎
│   ├── SiteAdapter trait 设计
│   ├── GitHub Trending 适配器
│   ├── Hacker News 适配器
│   ├── 通用 RSS 适配器
│   └── 代理支持的 HTTP 客户端
├── 1.4 LLM 客户端
│   ├── OpenAI Chat Completions 调用
│   ├── 总结 Prompt 设计
│   └── 翻译 Prompt 设计
├── 1.5 前端页面
│   ├── 内容流页面 (时间线)
│   ├── 站点管理页面
│   └── 配置面板页面
└── 1.6 集成测试
    └── 端到端链路：配置 → 抓取 → 分析 → 展示
```

---

## 10. 待定决策

| 议题 | 状态 | 备注 |
|------|------|------|
| 前端框架 | ✅ 已定：Svelte 5 + Tailwind CSS | |
| 桌面框架 | ✅ 已定：Tauri v2 | |
| 移动端 | ✅ 已定：MVP 不考虑 | |
| 内容抓取策略 | ✅ 已定：RSS 优先 + 全文补抓 | |
| 数据库 | ✅ 已定：SQLite | |
| LLM API | ✅ 已定：OpenAI Chat Completions (MVP) | |
| 前端路由方案 | ✅ 已定：无路由，Tab 切换 | App.svelte 中用变量控制，零外部依赖 |
| i18n | ✅ 已定：仅中文 | 应用界面不需要多语言 |
