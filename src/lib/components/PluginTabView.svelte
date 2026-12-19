<script lang="ts">
  import { onMount } from "svelte";
  import { safeInvoke, type PluginLauncherItem, type PluginTabData } from "../ipc";

  interface Props {
    pluginId: string;
    fallbackTitle?: string;
    onToast?: (msg: string) => void;
  }

  let { pluginId, fallbackTitle = "Plugin", onToast }: Props = $props();
  let data = $state<PluginTabData>({ title: "", subtitle: "", items: [] });
  let loading = $state(false);

  async function refresh() {
    loading = true;
    const res = await safeInvoke<PluginTabData>("query_tab_plugin", { id: pluginId });
    if (res) data = res;
    loading = false;
  }

  async function runItem(item: PluginLauncherItem) {
    if (item.url) {
      await safeInvoke("open_url_safe", { url: item.url });
      return;
    }
    if (item.exec) {
      await safeInvoke("launch_desktop_app", { exec: item.exec });
      onToast?.(`Opened ${item.title}`);
      return;
    }
    if (item.copy) {
      const ok = await safeInvoke("copy_clipboard_text", { text: item.copy });
      if (ok === null) await navigator.clipboard?.writeText(item.copy).catch(() => {});
      onToast?.(`Copied: ${item.copy.slice(0, 28)}`);
    }
  }

  onMount(() => {
    void refresh();
  });
</script>

<div class="ptab">
  <div class="ptab-head">
    <div class="ptab-titles">
      <span class="ptab-title">{data.title || fallbackTitle}</span>
      {#if data.subtitle}
        <span class="ptab-sub">{data.subtitle}</span>
      {/if}
    </div>
    <button type="button" class="ptab-ref" disabled={loading} onclick={() => void refresh()}>
      {loading ? "…" : "↻"}
    </button>
  </div>

  {#if loading && data.items.length === 0}
    <div class="ptab-empty">Loading…</div>
  {:else if data.items.length === 0}
    <div class="ptab-empty">No items</div>
  {:else}
    <div class="ptab-list">
      {#each data.items as item, idx (`${item.title}-${idx}`)}
        <button type="button" class="ptab-row" onclick={() => void runItem(item)}>
          <span
            class="ptab-badge"
            style:background={`${item.color || "#89b4fa"}22`}
            style:color={item.color || "#89b4fa"}
          >{item.badge || "•"}</span>
          <div class="ptab-meta">
            <div class="ptab-name">{item.title}</div>
            {#if item.subtitle}
              <div class="ptab-desc">{item.subtitle}</div>
            {/if}
          </div>
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .ptab { display: flex; flex-direction: column; gap: 6px; padding: 2px 0; }
  .ptab-head { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .ptab-titles { min-width: 0; display: flex; flex-direction: column; }
  .ptab-title { font-size: 11px; font-weight: 700; color: #eae2d4; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ptab-sub { font-size: 9.5px; color: #9e9689; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ptab-ref {
    border: 1px solid rgba(255, 255, 255, 0.12); background: rgba(255, 255, 255, 0.08);
    color: #eae2d4; border-radius: 7px; padding: 2px 7px; font: inherit; font-size: 11px; cursor: pointer;
  }
  .ptab-ref:hover { background: rgba(255, 255, 255, 0.16); }
  .ptab-empty { font-size: 10.5px; color: #9e9689; text-align: center; padding: 18px 8px; }
  .ptab-list { display: flex; flex-direction: column; gap: 4px; }
  .ptab-row {
    display: flex; align-items: center; gap: 8px; width: 100%; text-align: left;
    padding: 6px 8px; border-radius: 8px; border: 1px solid rgba(255, 255, 255, 0.07);
    background: rgba(255, 255, 255, 0.04); color: #eae2d4; font: inherit; cursor: pointer;
  }
  .ptab-row:hover { background: rgba(255, 255, 255, 0.1); }
  .ptab-badge {
    min-width: 24px; height: 22px; padding: 0 5px; border-radius: 6px;
    display: inline-flex; align-items: center; justify-content: center;
    font-size: 9.5px; font-weight: 700; flex-shrink: 0;
  }
  .ptab-meta { min-width: 0; flex: 1; }
  .ptab-name { font-size: 10.5px; font-weight: 700; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ptab-desc { font-size: 9.5px; color: #9e9689; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
