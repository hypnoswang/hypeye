<script lang="ts">
  import { addSite, updateSite } from "./lib/api";
  import type { Site, SiteInput } from "./lib/api";

  let { site = null, onSave, onCancel } = $props<{
    site?: Site | SiteInput | null;
    onSave: (data: SiteInput) => void;
    onCancel: () => void;
  }>();

  // ── Form state ──────────────────────────────────────────────────────────
  let name = $state("");
  let displayName = $state("");
  let baseUrl = $state("");
  let adapterType = $state("generic");
  let proxyRule = $state("");
  let enabled = $state(true);
  let errors = $state<Record<string, string>>({});

  let isEdit = $derived(site != null && "id" in site && site.id > 0);

  // Populate form when site prop changes (modal open / edit target switch)
  $effect(() => {
    if (site) {
      name = site.name;
      displayName = site.display_name;
      baseUrl = site.base_url;
      adapterType = site.adapter_type;
      proxyRule = site.proxy_rule ?? "";
      enabled = site.enabled ?? true;
    }
    errors = {};
  });

  // ── Adapter options ─────────────────────────────────────────────────────
  const adapterOptions = [
    { label: "通用 RSS", value: "generic" },
    { label: "Hacker News", value: "hn" },
    { label: "InfoQ", value: "infoq" },
    { label: "Google Developer Blog", value: "google_dev" },
    { label: "GitHub Trending", value: "github_trending" },
  ];

  // ── Handlers ────────────────────────────────────────────────────────────
  function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    errors = {};

    if (!name.trim()) errors.name = "此项为必填";
    if (!baseUrl.trim()) errors.base_url = "此项为必填";

    if (Object.keys(errors).length > 0) return;

    onSave({
      name: name.trim(),
      display_name: displayName.trim(),
      base_url: baseUrl.trim(),
      adapter_type: adapterType,
      proxy_rule: proxyRule || null,
      enabled,
    });
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="fixed inset-0 z-50 flex items-center justify-center bg-black/60"
  onclick={onCancel}
  onkeydown={(e: KeyboardEvent) => e.key === "Escape" && onCancel()}
  role="presentation"
>
  <!-- Dialog — stop propagation so overlay clicks don't close the dialog -->
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <div
    class="bg-gray-900 border border-gray-800 rounded-xl p-6 max-w-md w-full mx-4 space-y-4 shadow-2xl"
    onclick={(e: MouseEvent) => e.stopPropagation()}
    role="dialog"
    aria-modal="true"
    aria-label={isEdit ? "编辑站点" : "添加站点"}
  >
    <h2 class="text-lg font-semibold text-gray-100">
      {isEdit ? "编辑站点" : "添加站点"}
    </h2>

    <form onsubmit={handleSubmit} class="space-y-4">
      <!-- Adapter Type -->
      <label class="block space-y-1.5">
        <span class="text-sm font-medium text-gray-300">适配器类型</span>
        <select
          bind:value={adapterType}
          class="w-full px-3 py-2 bg-gray-800 border border-gray-700 rounded-lg
                 text-gray-100 text-sm focus:outline-none focus:border-blue-500
                 transition-colors"
        >
          {#each adapterOptions as opt}
            <option value={opt.value}>{opt.label}</option>
          {/each}
        </select>
      </label>

      <!-- Name -->
      <label class="block space-y-1.5">
        <span class="text-sm font-medium text-gray-300">英文标识</span>
        <input
          type="text"
          bind:value={name}
          placeholder="e.g. hacker_news"
          class="w-full px-3 py-2 bg-gray-800 border rounded-lg text-gray-100
                 text-sm placeholder:text-gray-500 focus:outline-none
                 transition-colors {errors.name ? 'border-red-500' : 'border-gray-700 focus:border-blue-500'}"
        />
        {#if errors.name}
          <p class="text-xs text-red-400">{errors.name}</p>
        {/if}
      </label>

      <!-- Display Name -->
      <label class="block space-y-1.5">
        <span class="text-sm font-medium text-gray-300">显示名称</span>
        <input
          type="text"
          bind:value={displayName}
          placeholder="e.g. Hacker News"
          class="w-full px-3 py-2 bg-gray-800 border border-gray-700 rounded-lg
                 text-gray-100 text-sm placeholder:text-gray-500
                 focus:outline-none focus:border-blue-500 transition-colors"
        />
      </label>

      <!-- Base URL -->
      <label class="block space-y-1.5">
        <span class="text-sm font-medium text-gray-300">站点地址</span>
        <input
          type="text"
          bind:value={baseUrl}
          placeholder="https://..."
          class="w-full px-3 py-2 bg-gray-800 border rounded-lg text-gray-100
                 text-sm placeholder:text-gray-500 focus:outline-none
                 transition-colors {errors.base_url ? 'border-red-500' : 'border-gray-700 focus:border-blue-500'}"
        />
        {#if errors.base_url}
          <p class="text-xs text-red-400">{errors.base_url}</p>
        {/if}
      </label>

      <!-- Proxy Rule -->
      <label class="block space-y-1.5">
        <span class="text-sm font-medium text-gray-300">代理设置</span>
        <select
          bind:value={proxyRule}
          class="w-full px-3 py-2 bg-gray-800 border border-gray-700 rounded-lg
                 text-gray-100 text-sm focus:outline-none focus:border-blue-500
                 transition-colors"
        >
          <option value="">不代理</option>
          <option value="proxy">使用代理</option>
        </select>
      </label>

      <!-- Enabled Toggle -->
      <label class="flex items-center justify-between cursor-pointer">
        <span class="text-sm font-medium text-gray-300">启用</span>
        <button
          type="button"
          role="switch"
          aria-checked={enabled}
          onclick={() => (enabled = !enabled)}
          class="relative inline-flex h-6 w-11 items-center rounded-full
                 transition-colors {enabled ? 'bg-blue-600' : 'bg-gray-700'}"
        >
          <span
            class="inline-block h-4 w-4 transform rounded-full bg-white shadow-sm
                   transition-transform {enabled ? 'translate-x-6' : 'translate-x-1'}"
          >
          </span>
        </button>
      </label>

      <!-- Action Buttons -->
      <div class="flex justify-end gap-3 pt-2">
        <button
          type="button"
          class="px-4 py-2 bg-gray-700 hover:bg-gray-600 rounded-lg text-sm
                 font-medium text-gray-200 transition-colors"
          onclick={onCancel}
        >
          取消
        </button>
        <button
          type="submit"
          class="px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded-lg text-sm
                 font-medium text-white transition-colors"
        >
          {isEdit ? "保存" : "添加"}
        </button>
      </div>
    </form>
  </div>
</div>
