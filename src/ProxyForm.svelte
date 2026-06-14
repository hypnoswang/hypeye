<script lang="ts">
  import {
    getProxyConfig,
    saveProxyConfig,
    testProxy,
    type ProxyConfig,
    type TestResult,
  } from "./lib/api";

  // ─── Form state ──────────────────────────────────────────────────────────
  let proxyType = $state("http");
  let host = $state("");
  let port = $state(1080);
  let username = $state("");
  let password = $state("");

  // ─── UI state ────────────────────────────────────────────────────────────
  let testResult = $state<TestResult | null>(null);
  let testing = $state(false);
  let saving = $state(false);
  let saveToast = $state<{ ok: boolean; visible: boolean }>({
    ok: false,
    visible: false,
  });

  let toastTimer: ReturnType<typeof setTimeout> | null = null;

  // ─── Load config on mount ────────────────────────────────────────────────
  $effect(() => {
    (async () => {
      const cfg = await getProxyConfig();
      if (cfg) {
        proxyType = cfg.proxy_type;
        host = cfg.host;
        port = cfg.port;
        username = cfg.username ?? "";
        password = cfg.password ?? "";
      }
    })();
  });

  // ─── Handlers ────────────────────────────────────────────────────────────
  async function handleSave() {
    saving = true;
    try {
      const config: ProxyConfig = {
        proxy_type: proxyType,
        host,
        port,
        username: username || null,
        password: password || null,
      };
      await saveProxyConfig(config);
      showToast(true);
    } catch {
      showToast(false);
    } finally {
      saving = false;
    }
  }

  async function handleTest() {
    testing = true;
    testResult = null;
    try {
      const config: ProxyConfig = {
        proxy_type: proxyType,
        host,
        port,
        username: username || null,
        password: password || null,
      };
      testResult = await testProxy(config, "https://www.google.com");
    } catch (e) {
      testResult = {
        success: false,
        message: e instanceof Error ? e.message : "连接测试失败",
        latency_ms: null,
      };
    } finally {
      testing = false;
    }
  }

  function showToast(ok: boolean) {
    if (toastTimer) clearTimeout(toastTimer);
    saveToast = { ok, visible: true };
    toastTimer = setTimeout(() => {
      saveToast = { ok: false, visible: false };
      toastTimer = null;
    }, 2000);
  }
</script>

<div class="space-y-4 max-w-md">
  <!-- 代理类型 -->
  <label class="block space-y-1.5">
    <span class="text-sm font-medium text-gray-300">代理类型</span>
    <select
      bind:value={proxyType}
      class="w-full px-3 py-2 bg-gray-800 border border-gray-700 rounded-md
             text-gray-100 text-sm focus:outline-none focus:border-blue-500
             transition-colors appearance-none cursor-pointer"
    >
      <option value="http">HTTP</option>
    </select>
  </label>

  <!-- 主机地址 -->
  <label class="block space-y-1.5">
    <span class="text-sm font-medium text-gray-300">主机地址</span>
    <input
      type="text"
      bind:value={host}
      placeholder="127.0.0.1"
      class="w-full px-3 py-2 bg-gray-800 border border-gray-700 rounded-md
             text-gray-100 text-sm placeholder-gray-500
             focus:outline-none focus:border-blue-500 transition-colors"
    />
  </label>

  <!-- 端口 -->
  <label class="block space-y-1.5">
    <span class="text-sm font-medium text-gray-300">端口</span>
    <input
      type="number"
      bind:value={port}
      placeholder="1080"
      class="w-full px-3 py-2 bg-gray-800 border border-gray-700 rounded-md
             text-gray-100 text-sm placeholder-gray-500
             focus:outline-none focus:border-blue-500 transition-colors"
    />
  </label>

  <!-- 用户名 -->
  <label class="block space-y-1.5">
    <span class="text-sm font-medium text-gray-300">用户名</span>
    <input
      type="text"
      bind:value={username}
      placeholder="选填"
      class="w-full px-3 py-2 bg-gray-800 border border-gray-700 rounded-md
             text-gray-100 text-sm placeholder-gray-500
             focus:outline-none focus:border-blue-500 transition-colors"
    />
  </label>

  <!-- 密码 -->
  <label class="block space-y-1.5">
    <span class="text-sm font-medium text-gray-300">密码</span>
    <input
      type="password"
      bind:value={password}
      placeholder="选填"
      class="w-full px-3 py-2 bg-gray-800 border border-gray-700 rounded-md
             text-gray-100 text-sm placeholder-gray-500
             focus:outline-none focus:border-blue-500 transition-colors"
    />
  </label>

  <!-- Buttons -->
  <div class="flex gap-3 pt-2">
    <button
      onclick={handleSave}
      disabled={saving}
      class="px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded-md text-sm font-medium
             transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
    >
      {saving ? "保存中..." : "保存配置"}
    </button>
    <button
      onclick={handleTest}
      disabled={testing}
      class="px-4 py-2 bg-gray-700 hover:bg-gray-600 rounded-md text-sm font-medium
             transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
    >
      {testing ? "测试中..." : "测试连接"}
    </button>
  </div>

  <!-- Save toast -->
  {#if saveToast.visible}
    <div
      class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-md text-sm
             {saveToast.ok
        ? 'bg-green-900/50 text-green-400'
        : 'bg-red-900/50 text-red-400'}"
    >
      {saveToast.ok ? "✓ 配置已保存" : "✗ 保存失败"}
    </div>
  {/if}

  <!-- Test result -->
  {#if testResult}
    <div
      class="p-3 rounded-md text-sm space-y-1
             {testResult.success
        ? 'bg-green-900/50 border border-green-800/50'
        : 'bg-red-900/50 border border-red-800/50'}"
    >
      <p class="font-medium {testResult.success ? 'text-green-300' : 'text-red-300'}">
        {testResult.success ? "✓ 连接成功" : "✗ 连接失败"}
      </p>
      <p class="text-gray-300">{testResult.message}</p>
      {#if testResult.latency_ms !== null}
        <p class="text-gray-400 text-xs">延迟: {testResult.latency_ms} ms</p>
      {/if}
    </div>
  {/if}
</div>
