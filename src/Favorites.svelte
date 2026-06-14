<script lang="ts">
  import { getContents, markFavorite, markRead } from './lib/api';
  import type { ContentWithState } from './lib/api';
  import ContentCard from './ContentCard.svelte';

  let items = $state<ContentWithState[]>([]);
  let total = $state(0);
  let loading = $state(true);
  let error = $state<string | null>(null);

  $effect(() => {
    loadFavorites();
  });

  async function loadFavorites() {
    loading = true;
    error = null;

    try {
      const result = await getContents({ favorites_only: true, page_size: 50 });
      items = result.items;
      total = result.total;
    } catch (e: unknown) {
      const msg = e instanceof Error ? e.message : String(e);
      error = msg || '加载失败，请稍后重试';
    } finally {
      loading = false;
    }
  }

  async function handleFavorite(id: number, favorited: boolean) {
    try {
      await markFavorite(id, favorited);
      if (!favorited) {
        // Remove from local list on unfavorite
        items = items.filter((item) => item.id !== id);
        total = total - 1;
      }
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

  function retry() {
    loadFavorites();
  }

  let countText = $derived(
    total > 0 ? `共 ${total} 条收藏` : ''
  );
</script>

<div class="max-w-3xl mx-auto">
  <!-- ─── Header ─── -->
  <div class="mb-4">
    <h1 class="text-lg font-bold text-gray-100">我的收藏</h1>
    {#if countText}
      <p class="text-sm text-gray-500 mt-0.5">{countText}</p>
    {/if}
  </div>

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

  <!-- ─── Content ─── -->
  {#if loading}
    <div class="flex items-center justify-center py-20">
      <span class="text-gray-500 animate-pulse">加载中...</span>
    </div>
  {:else if !loading && items.length === 0}
    <div class="flex flex-col items-center justify-center py-20 text-center">
      <p class="text-gray-400 text-base mb-2">还没有收藏任何内容</p>
      <p class="text-gray-600 text-sm">在内容流中点击星标即可收藏</p>
    </div>
  {:else}
    <div class="flex flex-col gap-3">
      {#each items as item (item.id)}
        <ContentCard
          content={item}
          onFavorite={(id: number, favorited: boolean) => handleFavorite(id, favorited)}
          onRead={(id: number, read: boolean) => handleRead(id, read)}
          expanded={false}
        />
      {/each}
    </div>
  {/if}
</div>
