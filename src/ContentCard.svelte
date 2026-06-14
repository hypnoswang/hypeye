<script lang="ts">
  import type { ContentWithState } from './lib/api';
  import { open } from '@tauri-apps/plugin-shell';

  let { content, onFavorite, onRead, expanded = false }: {
    content: ContentWithState;
    onFavorite?: (id: number, isFavorited: boolean) => void;
    onRead?: (id: number, isRead: boolean) => void;
    expanded?: boolean;
  } = $props();

  let isExpanded = $state(expanded);

  function toggleExpand() {
    isExpanded = !isExpanded;
  }

  function handleFavorite() {
    onFavorite?.(content.id, !content.is_favorited);
  }

  function handleOpenLink(url: string) {
    open(url);
  }

  function handleMarkRead() {
    onRead?.(content.id, !content.is_read);
  }

  function timeAgo(dateStr: string | null): string {
    if (!dateStr) return '';
    const now = Date.now();
    const then = new Date(dateStr).getTime();
    const diffSec = Math.floor((now - then) / 1000);

    if (diffSec < 60) return '刚刚';
    if (diffSec < 3600) return `${Math.floor(diffSec / 60)}分钟前`;
    if (diffSec < 86400) return `${Math.floor(diffSec / 3600)}小时前`;
    return `${Math.floor(diffSec / 86400)}天前`;
  }

  function aiStatusBadge(status: string): { label: string; classes: string } {
    switch (status) {
      case 'analyzing':
        return { label: '分析中', classes: 'bg-yellow-600/20 text-yellow-400 border border-yellow-600/30' };
      case 'completed':
        return { label: '已完成', classes: 'bg-green-600/20 text-green-400 border border-green-600/30' };
      case 'failed':
        return { label: '失败', classes: 'bg-red-600/20 text-red-400 border border-red-600/30' };
      default:
        return { label: status, classes: 'bg-gray-700 text-gray-400' };
    }
  }

  let badge = $derived(aiStatusBadge(content.ai_status));
  let agoText = $derived(timeAgo(content.published_at));
</script>

<div
  class="max-w-3xl mx-auto p-4 rounded-xl border-l-2 transition-colors
         {content.is_read ? 'border-transparent' : 'border-blue-500'}
         hover:bg-gray-800/50"
>
  <!-- Badges row: site + AI status -->
  <div class="flex items-center gap-2 mb-2">
    <span class="text-xs px-2 py-0.5 rounded-full bg-blue-600/20 text-blue-400 border border-blue-600/30">
      站点 #{content.site_id}
    </span>
    <span class="text-xs px-2 py-0.5 rounded-full {badge.classes}">
      {badge.label}
    </span>
  </div>

  <!-- Title -->
  <h3 class="text-lg font-semibold text-gray-100 mb-1 leading-snug">
    {content.title}
  </h3>

  <!-- Summary (line-clamped when collapsed) -->
  {#if content.summary}
    <p class="text-sm text-gray-400 mb-3 leading-relaxed {isExpanded ? '' : 'line-clamp-3'}">
      {content.summary}
    </p>
  {/if}

  <!-- Metadata row -->
  <div class="flex items-center gap-3 text-xs text-gray-500 mb-3 flex-wrap">
    {#if content.author}
      <span>{content.author}</span>
    {/if}
    {#if agoText}
      <span>{agoText}</span>
    {/if}
    {#if content.category}
      <span class="px-2 py-0.5 rounded-full bg-gray-800 text-gray-400">
        {content.category}
      </span>
    {/if}
  </div>

  <!-- Action buttons -->
  <div class="flex items-center gap-3">
    <button
      class="text-xs text-gray-500 hover:text-gray-300 transition-colors select-none"
      onclick={toggleExpand}
    >
      {isExpanded ? '收起 ▲' : '展开 ▼'}
    </button>

    <button
      class="text-sm transition-colors select-none
             {content.is_favorited
               ? 'text-yellow-400 hover:text-yellow-300'
               : 'text-gray-500 hover:text-yellow-400'}"
      onclick={handleFavorite}
      title={content.is_favorited ? '取消收藏' : '收藏'}
    >
      {content.is_favorited ? '★' : '☆'}
    </button>

    <button
      class="text-sm text-gray-500 hover:text-gray-300 transition-colors select-none"
      onclick={() => handleOpenLink(content.url)}
      title="在浏览器中打开"
    >
      ↗
    </button>

    <!-- Mark read / unread -->
    <button
      class="text-xs transition-colors select-none ml-auto
             {content.is_read
               ? 'text-gray-600 hover:text-gray-400'
               : 'text-blue-400 hover:text-blue-300'}"
      onclick={handleMarkRead}
    >
      {content.is_read ? '已读 ✓' : '标为已读'}
    </button>
  </div>

  <!-- Expanded: translation -->
  {#if isExpanded && content.translation}
    <div class="mt-4 pt-3 border-t border-gray-800">
      <span class="text-xs text-gray-500 mb-1.5 block font-medium">中文翻译</span>
      <p class="text-sm text-gray-300 leading-relaxed">{content.translation}</p>
    </div>
  {/if}
</div>
