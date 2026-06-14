<script lang="ts">
  import {
    getContents,
    getCrawlStatus,
    triggerCrawl,
    triggerAnalysis,
    markRead,
    markFavorite,
    type ContentWithState,
    type ContentList,
    type CrawlStatus,
  } from './lib/api';
  import { showError } from './lib/toast';
  import ContentCard from './ContentCard.svelte';

  // ─── State ───
  let items = $state<ContentWithState[]>([]);
  let total = $state(0);
  let currentPage = $state(1);
  const pageSize = 20;

  let loading = $state(false);
  let loadingMore = $state(false);
  let error = $state<string | null>(null);

  // Crawl / analysis
  let crawlStatus = $state<CrawlStatus | null>(null);
  let isCrawling = $state(false);
  let isAnalyzing = $state(false);
  let crawlPollTimer = $state<ReturnType<typeof setTimeout> | null>(null);

  // Filter
  let activeFilter = $state('全部');
  const filters = ['全部', '后端', '前端', 'AI', '工具', '安全'];

  let hasMore = $derived(items.length < total);

  let filteredItems = $derived(
    activeFilter === '全部'
      ? items
      : items.filter((item) => item.category === activeFilter)
  );

  // ─── Lifecycle ───
  $effect(() => {
    loadPage(1);
    checkOngoingCrawl();

    return () => {
      if (crawlPollTimer) clearTimeout(crawlPollTimer);
    };
  });

  // ─── Data Loading ───
  async function loadPage(page: number) {
    if (page === 1) {
      loading = true;
    } else {
      loadingMore = true;
    }
    error = null;

    try {
      const result: ContentList = await getContents({ page, page_size: pageSize });
      if (page === 1) {
        items = result.items;
      } else {
        items = [...items, ...result.items];
      }
      currentPage = result.page;
      total = result.total;
    } catch (e: unknown) {
      const msg = e instanceof Error ? e.message : String(e);
      error = msg || '加载失败，请稍后重试';
    } finally {
      loading = false;
      loadingMore = false;
    }
  }

  function loadMore() {
    loadPage(currentPage + 1);
  }

  function retry() {
    loadPage(1);
  }

  // ─── Crawl ───
  async function checkOngoingCrawl() {
    try {
      const status = await getCrawlStatus();
      if (status.running) {
        crawlStatus = status;
        isCrawling = true;
        startPolling();
      }
    } catch {
      // silently ignore initial check failures
    }
  }

  async function handleTriggerCrawl() {
    if (isCrawling) return;
    isCrawling = true;
    error = null;

    try {
      await triggerCrawl();
      startPolling();
    } catch (e: unknown) {
      const msg = e instanceof Error ? e.message : String(e);
      showError(msg || '抓取启动失败');
      isCrawling = false;
    }
  }

  function startPolling() {
    if (crawlPollTimer) clearTimeout(crawlPollTimer);
    pollCrawlStatus();
  }

  async function pollCrawlStatus() {
    try {
      const status = await getCrawlStatus();
      crawlStatus = status;

      if (status.running) {
        crawlPollTimer = setTimeout(pollCrawlStatus, 1500);
      } else {
        crawlPollTimer = null;
        isCrawling = false;
        loadPage(1);
        // Auto-trigger AI analysis after crawl completes
        handleTriggerAnalysis();
      }
    } catch {
      crawlPollTimer = setTimeout(pollCrawlStatus, 3000);
    }
  }

  // ─── Analysis ───
  async function handleTriggerAnalysis() {
    if (isAnalyzing) return;
    isAnalyzing = true;
    error = null;

    try {
      await triggerAnalysis();
      loadPage(1);
    } catch (e: unknown) {
      const msg = e instanceof Error ? e.message : String(e);
      showError(msg || '分析启动失败');
    } finally {
      isAnalyzing = false;
    }
  }

  // ─── Card Actions ───
  async function handleFavorite(id: number, favorited: boolean) {
    try {
      await markFavorite(id, favorited);
      items = items.map((item) =>
        item.id === id ? { ...item, is_favorited: favorited } : item
      );
    } catch (e: unknown) {
      const msg = e instanceof Error ? e.message : String(e);
      error = msg || '操作失败';
    }
  }

  async function handleRead(id: number, read: boolean) {
    try {
      await markRead(id, read);
      items = items.map((item) =>
        item.id === id ? { ...item, is_read: read } : item
      );
    } catch (e: unknown) {
      const msg = e instanceof Error ? e.message : String(e);
      error = msg || '操作失败';
    }
  }
</script>

<div class="max-w-3xl mx-auto">
  <!-- ─── Toolbar ─── -->
  <div class="flex items-center justify-between mb-4">
    <h1 class="text-lg font-bold text-gray-100">内容流</h1>
    <div class="flex gap-2">
      <button
        class="px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded-md text-sm font-medium transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
        disabled={isCrawling}
        onclick={handleTriggerCrawl}
      >
        {isCrawling ? '抓取中...' : '触发抓取'}
      </button>
      <button
        class="px-4 py-2 bg-green-600 hover:bg-green-700 rounded-md text-sm font-medium transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
        disabled={isAnalyzing}
        onclick={handleTriggerAnalysis}
      >
        {isAnalyzing ? '分析中...' : 'AI 分析'}
      </button>
    </div>
  </div>

  <!-- ─── Crawl Progress ─── -->
  {#if isCrawling && crawlStatus}
    <div class="mb-4 p-3 bg-blue-600/10 border border-blue-600/30 rounded-md">
      <div class="flex items-center justify-between mb-1.5">
        <span class="text-sm text-blue-300">
          正在抓取... {crawlStatus.completed_sites}/{crawlStatus.total_sites} 站点
        </span>
        <span class="text-xs text-blue-400">
          已获取 {crawlStatus.total_items} 条内容
        </span>
      </div>
      <div class="w-full bg-gray-800 rounded-full h-1.5 overflow-hidden">
        <div
          class="bg-blue-500 h-full rounded-full transition-all duration-500 ease-out"
          style="width: {crawlStatus.total_sites > 0
            ? (crawlStatus.completed_sites / crawlStatus.total_sites) * 100
            : 0}%"
        ></div>
      </div>
    </div>
  {/if}

  <!-- ─── Error ─── -->
  {#if error}
    <div class="mb-4 p-4 bg-red-600/10 border border-red-600/30 rounded-md">
      <p class="text-sm text-red-400 mb-2">{error}</p>
      <button
        class="px-4 py-1.5 bg-red-600 hover:bg-red-700 rounded-md text-sm font-medium transition-colors"
        onclick={retry}
      >
        重试
      </button>
    </div>
  {/if}

  <!-- ─── Filter Chips ─── -->
  <div class="flex gap-2 mb-4 flex-wrap">
    {#each filters as filter}
      <button
        class="px-3 py-1.5 rounded-md text-xs font-medium transition-colors
          {filter === activeFilter
            ? 'bg-blue-600 text-white'
            : 'bg-gray-800 text-gray-400 hover:text-gray-200 hover:bg-gray-700'}"
        onclick={() => (activeFilter = filter)}
      >
        {filter}
      </button>
    {/each}
  </div>

  <!-- ─── Content ─── -->
  {#if loading}
    <div class="flex items-center justify-center py-20">
      <span class="text-gray-500 animate-pulse">加载中...</span>
    </div>
  {:else if !loading && items.length === 0}
    <div class="flex flex-col items-center justify-center py-20 text-center">
      <p class="text-gray-500 text-sm mb-3">暂无内容，请先添加站点并触发抓取</p>
      <button
        class="px-4 py-2 border border-gray-600 text-gray-300 hover:bg-gray-800 rounded-md text-sm font-medium transition-colors"
        disabled={isCrawling}
        onclick={handleTriggerCrawl}
      >
        触发抓取
      </button>
    </div>
  {:else}
    <div class="flex flex-col gap-3">
      {#each filteredItems as item (item.id)}
        <ContentCard
          content={item}
          onFavorite={(id: number, favorited: boolean) => handleFavorite(id, favorited)}
          onRead={(id: number, read: boolean) => handleRead(id, read)}
          expanded={false}
        />
      {/each}
    </div>

    <!-- ─── Load More ─── -->
    {#if hasMore}
      <div class="flex justify-center py-6">
        <button
          class="px-6 py-2 bg-gray-800 hover:bg-gray-700 rounded-md text-sm text-gray-300 font-medium transition-colors disabled:opacity-50"
          disabled={loadingMore}
          onclick={loadMore}
        >
          {loadingMore ? '加载中...' : '加载更多'}
        </button>
      </div>
    {/if}

    <!-- ─── End of list ─── -->
    {#if !hasMore && items.length > 0}
      <div class="flex justify-center py-6">
        <span class="text-xs text-gray-600">—— 已加载全部 {total} 条内容 ——</span>
      </div>
    {/if}
  {/if}
</div>
