<script lang="ts">
  import { listSites, addSite, updateSite, deleteSite } from './lib/api';
  import type { Site, SiteInput } from './lib/api';
import SiteForm from './SiteForm.svelte';

  let sites = $state<Site[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);

  let showForm = $state(false);
  let editingSite = $state<Site | null>(null);

  let deleteTarget = $state<Site | null>(null);

  $effect(() => {
    loadSites();
  });

  async function loadSites() {
    loading = true;
    error = null;
    try {
      sites = await listSites();
    } catch (e: any) {
      error = e?.message ?? '加载站点列表失败';
    } finally {
      loading = false;
    }
  }

  async function handleToggle(site: Site) {
    try {
      await updateSite(site.id, { enabled: !site.enabled } as SiteInput);
      await loadSites();
    } catch (e: any) {
      error = e?.message ?? '更新站点状态失败';
    }
  }

  function handleAdd() {
    editingSite = null;
    showForm = true;
  }

  function handleEdit(site: Site) {
    editingSite = site;
    showForm = true;
  }

  function handleDeleteClick(site: Site) {
    deleteTarget = site;
  }

  async function confirmDelete() {
    if (!deleteTarget) return;
    try {
      await deleteSite(deleteTarget.id);
      deleteTarget = null;
      await loadSites();
    } catch (e: any) {
      error = e?.message ?? '删除站点失败';
      deleteTarget = null;
    }
  }

  function cancelDelete() {
    deleteTarget = null;
  }

  async function handleSave(data: SiteInput) {
    try {
      if (editingSite) {
        await updateSite(editingSite.id, data);
      } else {
        await addSite(data);
      }
      showForm = false;
      editingSite = null;
      await loadSites();
    } catch (e: any) {
      error = e?.message ?? '保存站点失败';
    }
  }

  function handleCancel() {
    showForm = false;
    editingSite = null;
  }

  function adapterBadge(type: string): { label: string; cls: string } {
    const map: Record<string, { label: string; cls: string }> = {
      hn:               { label: 'HN',         cls: 'bg-orange-900/60 text-orange-300 ring-orange-700/50' },
      infoq:            { label: 'InfoQ',      cls: 'bg-blue-900/60 text-blue-300 ring-blue-700/50' },
      google_dev:       { label: 'Google Dev', cls: 'bg-green-900/60 text-green-300 ring-green-700/50' },
      github_trending:  { label: 'GitHub',     cls: 'bg-purple-900/60 text-purple-300 ring-purple-700/50' },
    };
    return map[type] ?? { label: type, cls: 'bg-gray-800 text-gray-300 ring-gray-700/50' };
  }
</script>

<div class="max-w-3xl mx-auto px-4 py-8">
  <!-- Header -->
  <div class="flex items-center justify-between mb-8">
    <h1 class="text-2xl font-bold text-gray-100 tracking-tight">站点管理</h1>
    <button
      onclick={handleAdd}
      class="inline-flex items-center gap-2 px-4 py-2.5 bg-blue-600 hover:bg-blue-500 active:bg-blue-700
             text-sm font-medium text-white rounded-lg transition-colors duration-150
             focus:outline-none focus:ring-2 focus:ring-blue-500/50 focus:ring-offset-2 focus:ring-offset-gray-950"
    >
      <svg class="w-4 h-4" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" d="M12 4.5v15m7.5-7.5h-15" />
      </svg>
      添加站点
    </button>
  </div>

  <!-- Error banner -->
  {#if error}
    <div class="mb-6 flex items-start gap-3 rounded-lg border border-red-800/60 bg-red-950/50 px-4 py-3">
      <svg class="mt-0.5 h-4 w-4 shrink-0 text-red-400" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" d="M12 9v3.75m9-.75a9 9 0 1 1-18 0 9 9 0 0 1 18 0Zm-9 3.75h.008v.008H12v-.008Z" />
      </svg>
      <div class="flex-1">
        <p class="text-sm text-red-300">{error}</p>
      </div>
      <button
        onclick={() => (error = null)}
        class="shrink-0 text-red-400 hover:text-red-300 transition-colors"
      >
        <svg class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" d="M6 18 18 6M6 6l12 12" />
        </svg>
      </button>
    </div>
  {/if}

  <!-- Loading -->
  {#if loading}
    <div class="flex items-center justify-center py-20">
      <div class="h-8 w-8 animate-spin rounded-full border-2 border-gray-600 border-t-blue-400"></div>
    </div>

  {:else if sites.length === 0}
    <!-- Empty state -->
    <div class="flex flex-col items-center justify-center py-20 text-center">
      <div class="mb-4 flex h-16 w-16 items-center justify-center rounded-full bg-gray-800/60">
        <svg class="h-8 w-8 text-gray-500" fill="none" stroke="currentColor" stroke-width="1.5" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" d="M12 21a9.004 9.004 0 0 0 8.716-6.747M12 21a9.004 9.004 0 0 1-8.716-6.747M12 21c2.485 0 4.5-4.03 4.5-9S14.485 3 12 3m0 18c-2.485 0-4.5-4.03-4.5-9S9.515 3 12 3m0 0a8.997 8.997 0 0 1 7.843 4.582M12 3a8.997 8.997 0 0 0-7.843 4.582m15.686 0A11.953 11.953 0 0 1 12 10.5c-2.998 0-5.74-1.1-7.843-2.918m15.686 0A8.959 8.959 0 0 1 21 12c0 .778-.099 1.533-.284 2.253m0 0A17.919 17.919 0 0 1 12 16.5c-3.162 0-6.133-.815-8.716-2.247m0 0A9.015 9.015 0 0 1 3 12c0-1.605.42-3.113 1.157-4.418" />
        </svg>
      </div>
      <p class="mb-2 text-base text-gray-400">还没有添加任何站点</p>
      <p class="mb-6 text-sm text-gray-500">点击下方按钮，添加您的第一个内容源站点</p>
      <button
        onclick={handleAdd}
        class="inline-flex items-center gap-2 px-5 py-2.5 bg-blue-600 hover:bg-blue-500 active:bg-blue-700
               text-sm font-medium text-white rounded-lg transition-colors duration-150
               focus:outline-none focus:ring-2 focus:ring-blue-500/50 focus:ring-offset-2 focus:ring-offset-gray-950"
      >
        <svg class="w-4 h-4" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" d="M12 4.5v15m7.5-7.5h-15" />
        </svg>
        添加第一个站点
      </button>
    </div>

  {:else}
    <!-- Site list -->
    <ul class="space-y-3">
      {#each sites as site (site.id)}
        <li class="group flex items-center gap-4 rounded-xl border border-gray-800 bg-gray-900
                   px-5 py-4 transition-colors duration-150 hover:bg-gray-800/50">
          <!-- Adapter badge -->
          <span class="shrink-0 inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-semibold
                       ring-1 ring-inset {adapterBadge(site.adapter_type).cls}">
            {adapterBadge(site.adapter_type).label}
          </span>

          <!-- Site info -->
          <div class="flex-1 min-w-0">
            <p class="text-sm font-medium text-gray-100 truncate">
              {site.display_name ?? site.name}
            </p>
            <p class="text-xs text-gray-400 truncate mt-0.5">
              {site.base_url}
            </p>
          </div>

          <!-- Actions -->
          <div class="flex items-center gap-1 shrink-0">
            <!-- Toggle -->
            <label class="relative inline-flex items-center cursor-pointer" title={site.enabled ? '已启用' : '已禁用'}>
              <input
                type="checkbox"
                class="sr-only peer"
                checked={site.enabled}
                onchange={() => handleToggle(site)}
              />
              <div class="w-9 h-5 rounded-full transition-colors duration-200
                          bg-gray-700 peer-checked:bg-blue-600
                          after:content-[''] after:absolute after:top-0.5 after:start-[2px]
                          after:bg-white after:rounded-full after:h-4 after:w-4
                          after:transition-transform after:duration-200
                          peer-checked:after:translate-x-full rtl:peer-checked:after:-translate-x-full
                          peer-focus:ring-2 peer-focus:ring-blue-500/30 peer-focus:ring-offset-2 peer-focus:ring-offset-gray-900">
              </div>
            </label>

            <!-- Edit -->
            <button
              onclick={() => handleEdit(site)}
              class="p-2 rounded-lg text-gray-400 hover:text-gray-200 hover:bg-gray-700/60
                     transition-colors duration-150 opacity-0 group-hover:opacity-100
                     focus:outline-none focus:ring-2 focus:ring-gray-500/30"
              title="编辑"
            >
              <svg class="w-4 h-4" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" d="m16.862 4.487 1.687-1.688a1.875 1.875 0 1 1 2.652 2.652L10.582 16.07a4.5 4.5 0 0 1-1.897 1.13L6 18l.8-2.685a4.5 4.5 0 0 1 1.13-1.897l8.932-8.931Zm0 0L19.5 7.125M18 14v4.75A2.25 2.25 0 0 1 15.75 21H5.25A2.25 2.25 0 0 1 3 18.75V8.25A2.25 2.25 0 0 1 5.25 6H10" />
              </svg>
            </button>

            <!-- Delete -->
            <button
              onclick={() => handleDeleteClick(site)}
              class="p-2 rounded-lg text-gray-400 hover:text-red-400 hover:bg-red-950/40
                     transition-colors duration-150 opacity-0 group-hover:opacity-100
                     focus:outline-none focus:ring-2 focus:ring-red-500/30"
              title="删除"
            >
              <svg class="w-4 h-4" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" d="m14.74 9-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 0 1-2.244 2.077H8.084a2.25 2.25 0 0 1-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 0 0-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 0 1 3.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 0 0-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 0 0-7.5 0" />
              </svg>
            </button>
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<!-- Site form dialog -->
{#if showForm}
  <div class="fixed inset-0 z-50 flex items-start justify-center pt-[10vh] px-4"
       role="dialog" aria-modal="true">
    <!-- Backdrop -->
    <button
      class="fixed inset-0 bg-black/60 backdrop-blur-sm cursor-default"
      onclick={handleCancel}
      aria-label="关闭"
    ></button>
    <!-- Panel -->
    <div class="relative z-10 w-full max-w-lg max-h-[80vh] overflow-y-auto
                rounded-2xl border border-gray-800 bg-gray-900 shadow-2xl shadow-black/40">
      <SiteForm site={editingSite} onSave={handleSave} onCancel={handleCancel} />
    </div>
  </div>
{/if}

<!-- Delete confirmation dialog -->
{#if deleteTarget}
  <div class="fixed inset-0 z-50 flex items-center justify-center px-4"
       role="alertdialog" aria-modal="true">
    <!-- Backdrop -->
    <div class="fixed inset-0 bg-black/60 backdrop-blur-sm"></div>
    <!-- Panel -->
    <div class="relative z-10 w-full max-w-md rounded-2xl border border-gray-800 bg-gray-900
                shadow-2xl shadow-black/40 p-6">
      <div class="flex items-start gap-4">
        <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-full bg-red-950/60 ring-1 ring-red-800/60">
          <svg class="h-5 w-5 text-red-400" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" d="M12 9v3.75m-9.303 3.376c-.866 1.5.217 3.374 1.948 3.374h14.71c1.73 0 2.813-1.874 1.948-3.374L13.949 3.378c-.866-1.5-3.032-1.5-3.898 0L2.697 16.126ZM12 15.75h.007v.008H12v-.008Z" />
          </svg>
        </div>
        <div class="flex-1 min-w-0">
          <h3 class="text-base font-semibold text-gray-100">确认删除</h3>
          <p class="mt-1.5 text-sm text-gray-400">
            确定要删除站点 <span class="font-medium text-gray-200">{deleteTarget.display_name ?? deleteTarget.name}</span> 吗？所有相关数据将被清除。
          </p>
        </div>
      </div>
      <div class="mt-6 flex justify-end gap-3">
        <button
          onclick={cancelDelete}
          class="px-4 py-2 rounded-lg text-sm font-medium text-gray-300
                 bg-gray-800 hover:bg-gray-700 active:bg-gray-600
                 transition-colors duration-150
                 focus:outline-none focus:ring-2 focus:ring-gray-500/30"
        >
          取消
        </button>
        <button
          onclick={confirmDelete}
          class="px-4 py-2 rounded-lg text-sm font-medium text-white
                 bg-red-600 hover:bg-red-500 active:bg-red-700
                 transition-colors duration-150
                 focus:outline-none focus:ring-2 focus:ring-red-500/50 focus:ring-offset-2 focus:ring-offset-gray-900"
        >
          确定删除
        </button>
      </div>
    </div>
  </div>
{/if}
