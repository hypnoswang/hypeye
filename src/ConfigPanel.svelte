<script lang="ts">
  import ProxyForm from "./ProxyForm.svelte";
  import LLMConfig from "./LLMConfig.svelte";

  let activeTab = $state<"proxy" | "llm">("proxy");
</script>

<div class="max-w-2xl mx-auto mt-6 space-y-6">
  <!-- Header -->
  <div class="space-y-1">
    <h1 class="text-lg font-bold text-gray-100">配置</h1>
    <p class="text-sm text-gray-400">配置网络代理和 LLM API 连接</p>
  </div>

  <!-- Sub-tabs -->
  <div class="inline-flex bg-gray-900 rounded-lg p-1 gap-1">
    <button
      class="px-4 py-2 rounded-md text-sm font-medium transition-colors
             {activeTab === 'proxy'
        ? 'bg-blue-600 text-white'
        : 'bg-gray-800 text-gray-400 hover:text-gray-200'}"
      onclick={() => (activeTab = "proxy")}
    >
      代理
    </button>
    <button
      class="px-4 py-2 rounded-md text-sm font-medium transition-colors
             {activeTab === 'llm'
        ? 'bg-blue-600 text-white'
        : 'bg-gray-800 text-gray-400 hover:text-gray-200'}"
      onclick={() => (activeTab = "llm")}
    >
      LLM API
    </button>
  </div>

  <!-- Tab content -->
  {#if activeTab === "proxy"}
    <ProxyForm />
  {:else}
    <LLMConfig />
  {/if}
</div>
