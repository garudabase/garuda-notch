<script lang="ts">
  import { onMount } from "svelte";
  import { safeInvoke, type PluginManifest } from "../ipc";
  import type { Lang } from "../i18n";

  interface Props {
    lang?: Lang;
  }

  let { lang = "en" }: Props = $props();
  let pluginsDir = $state("~/.config/garuda-notch/plugins");
  let plugins = $state<PluginManifest[]>([]);
  let busy = $state(false);
  let statusMsg = $state("");

  async function refresh() {
    busy = true;
    const [dir, list] = await Promise.all([
      safeInvoke<string>("get_plugins_dir"),
      safeInvoke<PluginManifest[]>("reload_plugins"),
    ]);
    if (dir) pluginsDir = dir;
    if (list) plugins = list;
    busy = false;
  }

  async function toggle(p: PluginManifest) {
    const next = !p.enabled;
    await safeInvoke("toggle_plugin", { id: p.id, enabled: next });
    plugins = plugins.map((it) => (it.id === p.id ? { ...it, enabled: next } : it));
  }

  async function installExamples() {
    busy = true;
    const created = await safeInvoke<string[]>("install_example_plugins");
    statusMsg = created && created.length > 0
      ? (lang === "id" ? `Contoh dibuat: ${created.join(", ")}` : `Created: ${created.join(", ")}`)
      : (lang === "id" ? "Contoh plugin sudah ada." : "Example plugins already exist.");
    await refresh();
  }

  onMount(() => {
    void refresh();
  });
</script>

<div class="plug-wrap">
  <div class="row-between">
    <span class="group-label">{lang === "id" ? "Direktori Plugin" : "Plugins Directory"}</span>
    <div class="btn-row">
      <button type="button" class="mini-btn" disabled={busy} onclick={() => void refresh()}>
        {lang === "id" ? "Muat Ulang" : "Reload"}
      </button>
      <button type="button" class="mini-btn accent" onclick={() => void safeInvoke("open_local_path", { path: pluginsDir })}>
        {lang === "id" ? "Buka Folder" : "Open Folder"}
      </button>
    </div>
  </div>

  <div class="path-box">{pluginsDir}</div>

  <div class="row-between">
    <span class="group-label">{lang === "id" ? "Plugin Terpasang" : "Installed Plugins"} ({plugins.length})</span>
    <button type="button" class="mini-btn" disabled={busy} onclick={() => void installExamples()}>
      {lang === "id" ? "+ Buat Contoh Plugin" : "+ Install Examples"}
    </button>
  </div>

  {#if statusMsg}
    <div class="status-msg">{statusMsg}</div>
  {/if}

  {#if plugins.length === 0}
    <div class="empty-box">
      {lang === "id"
        ? "Belum ada plugin. Klik '+ Buat Contoh Plugin' untuk membuat contoh widget pill (Bash) & prefix launcher (Python)."
        : "No plugins found. Click '+ Install Examples' to scaffold a Bash pill widget and a Python prefix launcher."}
    </div>
  {:else}
    <div class="plug-list">
      {#each plugins as p (p.id)}
        <div class="plug-card">
          <div class="plug-meta">
            <div class="plug-title">
              <span>{p.name}</span>
              <span class="type-tag">{p.type}{p.prefix ? ` (${p.prefix})` : ""}</span>
            </div>
            <div class="plug-sub">{p.description || p.exec}</div>
          </div>
          <label class="switch">
            <input type="checkbox" checked={p.enabled} onchange={() => void toggle(p)} />
          </label>
        </div>
      {/each}
    </div>
  {/if}

  <div class="group-label">CLI API (--osd / --progress)</div>
  <pre class="cli-box">garuda-notch --osd "Build Succeeded" --icon check --color "#a6e3a1"
garuda-notch --progress 75 --label "Uploading..."
garuda-notch --hide-osd
garuda-notch --reload-plugins</pre>
</div>

<style>
  .plug-wrap { display: flex; flex-direction: column; gap: 8px; }
  .row-between { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .group-label { font-size: 10.5px; font-weight: 700; color: #9e9689; text-transform: uppercase; letter-spacing: 0.4px; }
  .btn-row { display: flex; gap: 6px; }
  .mini-btn {
    border: 1px solid rgba(255, 255, 255, 0.12); background: rgba(255, 255, 255, 0.07);
    color: #eae2d4; border-radius: 7px; padding: 4px 9px; font: inherit; font-size: 10.5px; font-weight: 700; cursor: pointer;
  }
  .mini-btn:hover { background: rgba(255, 255, 255, 0.14); }
  .mini-btn.accent { background: rgba(137, 180, 250, 0.16); border-color: rgba(137, 180, 250, 0.35); color: #89b4fa; }
  .path-box {
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 10.5px; color: #a6e3a1;
    background: rgba(0, 0, 0, 0.35); border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 8px; padding: 6px 9px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  }
  .status-msg { font-size: 10.5px; color: #a6e3a1; }
  .empty-box {
    font-size: 11px; color: #9e9689; line-height: 1.45;
    background: rgba(255, 255, 255, 0.04); border: 1px dashed rgba(255, 255, 255, 0.12);
    border-radius: 9px; padding: 10px 12px;
  }
  .plug-list { display: flex; flex-direction: column; gap: 6px; }
  .plug-card {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 8px 10px; border-radius: 9px;
    background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.08);
  }
  .plug-meta { min-width: 0; flex: 1; }
  .plug-title { display: flex; align-items: center; gap: 6px; font-size: 11.5px; font-weight: 700; color: #eae2d4; }
  .type-tag {
    font-size: 9.5px; padding: 1px 6px; border-radius: 999px;
    background: rgba(203, 166, 247, 0.16); color: #cba6f7; font-weight: 700;
  }
  .plug-sub { font-size: 10px; color: #9e9689; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; margin-top: 2px; }
  .switch input { accent-color: var(--accent, #89b4fa); cursor: pointer; }
  .cli-box {
    margin: 0; padding: 8px 10px; border-radius: 8px; font-size: 10px; line-height: 1.45;
    background: rgba(0, 0, 0, 0.42); border: 1px solid rgba(255, 255, 255, 0.08);
    color: #cdd6f4; overflow-x: auto; user-select: text;
  }
</style>
