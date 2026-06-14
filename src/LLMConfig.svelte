<script lang="ts">
  import {
    getLlmConfig,
    saveLlmConfig,
    testLlmConnection,
    type LlmConfig,
    type TestResult,
  } from "./lib/api";

  // ── Form state ──────────────────────────────────────────────────────────
  let baseUrl = $state("");
  let apiKey = $state("");
  let model = $state("");
  let showKey = $state(false);

  // ── UI state ────────────────────────────────────────────────────────────
  let saving = $state(false);
  let testing = $state(false);
  let testResult = $state<TestResult | null>(null);
  let toast = $state({ msg: "", visible: false });

  // ── Auto-load config on mount ───────────────────────────────────────────
  $effect(() => {
    (async () => {
      try {
        const config: LlmConfig | null = await getLlmConfig();
        if (config) {
          baseUrl = config.base_url;
          apiKey = config.api_key;
          model = config.model;
        }
      } catch {
        // Config not yet set — leave fields empty
      }
    })();
  });

  // ── Toast helper ────────────────────────────────────────────────────────
  function showToast(msg: string) {
    toast = { msg, visible: true };
    setTimeout(() => {
      toast = { ...toast, visible: false };
    }, 2000);
  }

  // ── Actions ─────────────────────────────────────────────────────────────
  async function handleSave() {
    saving = true;
    try {
      await saveLlmConfig({ base_url: baseUrl, api_key: apiKey, model });
      showToast("配置已保存");
    } catch (e: unknown) {
      const errMsg = e instanceof Error ? e.message : String(e);
      showToast(`保存失败: ${errMsg}`);
    } finally {
      saving = false;
    }
  }

  async function handleTest() {
    testing = true;
    testResult = null;
    try {
      testResult = await testLlmConnection({
        base_url: baseUrl,
        api_key: apiKey,
        model,
      });
    } catch (e: unknown) {
      const errMsg = e instanceof Error ? e.message : String(e);
      testResult = { success: false, message: `连接失败: ${errMsg}`, latency_ms: null };
    } finally {
      testing = false;
    }
  }
</script>

<div class="space-y-4 max-w-md">
  <!-- Toast -->
  {#if toast.visible}
    <div
      class="fixed top-4 right-4 z-50 px-4 py-2 bg-gray-800 border border-gray-700 rounded-md
             text-sm text-gray-200 shadow-lg animate-pulse"
    >
      {toast.msg}
    </div>
  {/if}

  <!-- API 地址 -->
  <div class="space-y-1.5">
    <label for="base-url" class="block text-sm font-medium text-gray-300"
      >API 地址</label
    >
    <input
      id="base-url"
      type="text"
      bind:value={baseUrl}
      placeholder="https://api.openai.com/v1"
      class="w-full px-3 py-2 bg-gray-800 border border-gray-700 rounded-md text-sm
             text-gray-200 placeholder-gray-500
             focus:outline-none focus:border-blue-500 focus:ring-1 focus:ring-blue-500/30
             transition-colors"
    />
  </div>

  <!-- API Key -->
  <div class="space-y-1.5">
    <label for="api-key" class="block text-sm font-medium text-gray-300"
      >API Key</label
    >
    <div class="relative">
      <input
        id="api-key"
        type={showKey ? "text" : "password"}
        bind:value={apiKey}
        placeholder="sk-..."
        class="w-full px-3 py-2 pr-10 bg-gray-800 border border-gray-700 rounded-md text-sm
               text-gray-200 placeholder-gray-500
               focus:outline-none focus:border-blue-500 focus:ring-1 focus:ring-blue-500/30
               transition-colors"
      />
      <button
        type="button"
        class="absolute right-2 top-1/2 -translate-y-1/2 p-1 text-gray-500
               hover:text-gray-300 transition-colors rounded
               focus:outline-none focus:text-gray-300"
        onclick={() => (showKey = !showKey)}
        title={showKey ? "隐藏" : "显示"}
      >
        {showKey ? "🙈" : "👁"}
      </button>
    </div>
  </div>

  <!-- 模型 -->
  <div class="space-y-1.5">
    <label for="model" class="block text-sm font-medium text-gray-300"
      >模型</label
    >
    <input
      id="model"
      type="text"
      bind:value={model}
      placeholder="gpt-4o-mini"
      class="w-full px-3 py-2 bg-gray-800 border border-gray-700 rounded-md text-sm
             text-gray-200 placeholder-gray-500
             focus:outline-none focus:border-blue-500 focus:ring-1 focus:ring-blue-500/30
             transition-colors"
    />
  </div>

  <!-- Action buttons -->
  <div class="flex gap-3 pt-1">
    <button
      class="flex-1 px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded-md text-sm
             font-medium transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
      disabled={saving}
      onclick={handleSave}
    >
      {saving ? "保存中..." : "保存配置"}
    </button>
    <button
      class="flex-1 px-4 py-2 bg-gray-700 hover:bg-gray-600 border border-gray-600
             rounded-md text-sm font-medium transition-colors
             disabled:opacity-50 disabled:cursor-not-allowed"
      disabled={testing}
      onclick={handleTest}
    >
      {testing ? "测试中..." : "测试连接"}
    </button>
  </div>

  <!-- Test result -->
  {#if testResult}
    <div
      class="mt-3 px-4 py-3 rounded-md text-sm space-y-1
             {testResult.success
        ? 'bg-green-900/50 border border-green-800 text-green-200'
        : 'bg-red-900/50 border border-red-800 text-red-200'}"
    >
      <p>{testResult.message}</p>
      {#if testResult.latency_ms !== null && testResult.latency_ms !== undefined}
        <p class="text-xs opacity-70">
          延迟: {testResult.latency_ms}ms
        </p>
      {/if}
    </div>
  {/if}
</div>
