<script lang="ts">
  import ContentFeed from "./ContentFeed.svelte";
  import SiteManager from "./SiteManager.svelte";
  import ConfigPanel from "./ConfigPanel.svelte";
  import Favorites from "./Favorites.svelte";
  import { globalError, clearError } from "./lib/toast";

  let activeTab = $state("feed");
  let toastMsg = $state("");

  globalError.subscribe((msg) => (toastMsg = msg));

  const tabs = [
    { id: "feed", label: "内容流" },
    { id: "sites", label: "站点管理" },
    { id: "config", label: "配置" },
    { id: "favorites", label: "收藏" },
  ];
</script>

<main class="min-h-screen bg-gray-950 text-gray-100">
  <!-- Global Error Toast -->
  {#if toastMsg}
    <div class="fixed top-3 left-1/2 -translate-x-1/2 z-50 flex items-center gap-3
                px-4 py-2.5 bg-red-600/90 backdrop-blur border border-red-500/50
                rounded-lg shadow-lg shadow-red-600/20 text-sm text-white
                animate-in fade-in slide-in-from-top-2">
      <span class="shrink-0">✗</span>
      <span>{toastMsg}</span>
      <button
        class="ml-2 shrink-0 text-red-300 hover:text-white transition-colors"
        onclick={clearError}
      >
        ✕
      </button>
    </div>
  {/if}

  <!-- Tab Bar -->
  <nav class="flex gap-1 p-2 bg-gray-900 border-b border-gray-800">
    {#each tabs as tab}
      <button
        class="px-4 py-2 rounded-md text-sm font-medium transition-colors
               {activeTab === tab.id
          ? 'bg-blue-600 text-white'
          : 'text-gray-400 hover:text-gray-200 hover:bg-gray-800'}"
        onclick={() => (activeTab = tab.id)}
      >
        {tab.label}
      </button>
    {/each}
  </nav>

  <!-- Tab Content -->
  <section class="p-4">
    {#if activeTab === "feed"}
      <ContentFeed />
    {:else if activeTab === "sites"}
      <SiteManager />
    {:else if activeTab === "config"}
      <ConfigPanel />
    {:else if activeTab === "favorites"}
      <Favorites />
    {/if}
  </section>
</main>
