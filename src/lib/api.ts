import { invoke } from "@tauri-apps/api/core";

// ─── Types (mirrors Rust structs) ──────────────────────────────────────────

export interface Site {
  id: number;
  name: string;
  display_name: string;
  base_url: string;
  adapter_type: string;
  proxy_rule: string | null;
  enabled: boolean;
  created_at: string;
}

export interface SiteInput {
  name: string;
  display_name: string;
  base_url: string;
  adapter_type: string;
  proxy_rule?: string | null;
  enabled?: boolean;
}

export interface Content {
  id: number;
  site_id: number;
  title: string;
  url: string;
  original_text: string;
  summary: string | null;
  category: string | null;
  translation: string | null;
  author: string | null;
  published_at: string | null;
  crawled_at: string;
  ai_status: string;
  raw_html: string | null;
}

export interface ContentWithState {
  // Content fields are flattened (see Rust #[serde(flatten)])
  id: number;
  site_id: number;
  title: string;
  url: string;
  original_text: string;
  summary: string | null;
  category: string | null;
  translation: string | null;
  author: string | null;
  published_at: string | null;
  crawled_at: string;
  ai_status: string;
  raw_html: string | null;
  // User state fields
  is_read: boolean;
  is_favorited: boolean;
  tags: string | null;
}

export interface ContentList {
  items: ContentWithState[];
  total: number;
  page: number;
  page_size: number;
}

export interface ContentQuery {
  page?: number;
  page_size?: number;
  favorites_only?: boolean;
  ai_status?: string | null;
  site_id?: number | null;
}

export interface ProxyConfig {
  proxy_type: string; // "socks5" | "http"
  host: string;
  port: number;
  username: string | null;
  password: string | null;
}

export interface LlmConfig {
  base_url: string;
  api_key: string;
  model: string;
}

export interface TestResult {
  success: boolean;
  message: string;
  latency_ms: number | null;
}

export interface CrawlResult {
  site_name: string;
  items_found: number;
  items_new: number;
  error: string | null;
}

export interface CrawlStatus {
  running: boolean;
  total_sites: number;
  completed_sites: number;
  total_items: number;
  results: CrawlResult[];
}

export interface AnalysisReport {
  total: number;
  succeeded: number;
  failed: number;
  errors: string[];
}

// ─── API Functions ─────────────────────────────────────────────────────────

// Config
export function getProxyConfig(): Promise<ProxyConfig | null> {
  return invoke("get_proxy_config");
}

export function saveProxyConfig(config: ProxyConfig): Promise<void> {
  return invoke("save_proxy_config", { config });
}

export function getLlmConfig(): Promise<LlmConfig | null> {
  return invoke("get_llm_config");
}

export function saveLlmConfig(config: LlmConfig): Promise<void> {
  return invoke("save_llm_config", { config });
}

export function testProxy(proxy: ProxyConfig, testUrl: string): Promise<TestResult> {
  return invoke("test_proxy", { proxy, testUrl });
}

export function testLlmConnection(config: LlmConfig): Promise<TestResult> {
  return invoke("test_llm_connection", { config });
}

// Sites
export function listSites(): Promise<Site[]> {
  return invoke("list_sites");
}

export function addSite(site: SiteInput, detectRss?: boolean): Promise<Site> {
  return invoke("add_site", { site, detectRss });
}

export function updateSite(site: Site): Promise<void> {
  return invoke("update_site", { site });
}

export function deleteSite(id: number): Promise<void> {
  return invoke("delete_site", { id });
}

// Contents
export function getContents(query: ContentQuery): Promise<ContentList> {
  return invoke("get_contents", { query });
}

export function getContentDetail(id: number): Promise<ContentWithState> {
  return invoke("get_content_detail", { id });
}

export function markRead(contentId: number, isRead: boolean): Promise<void> {
  return invoke("mark_read", { contentId, isRead });
}

export function markFavorite(contentId: number, isFavorited: boolean): Promise<void> {
  return invoke("mark_favorite", { contentId, isFavorited });
}

export function deleteOldContents(retentionDays: number): Promise<number> {
  return invoke("delete_old_contents", { retentionDays });
}

// Crawl
export function triggerCrawl(proxy?: ProxyConfig | null): Promise<CrawlResult[]> {
  return invoke("trigger_crawl", { proxy });
}

export function getCrawlStatus(): Promise<CrawlStatus> {
  return invoke("get_crawl_status");
}

// LLM Analysis
export function triggerAnalysis(): Promise<AnalysisReport> {
  return invoke("trigger_analysis");
}

export function retryAnalysis(contentIds: number[]): Promise<AnalysisReport> {
  return invoke("retry_analysis", { contentIds });
}
