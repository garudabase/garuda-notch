<script lang="ts">
  import { flip } from "svelte/animate";
  import { scale } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import Icon from "./Icon.svelte";
  import { ICON_PATHS, type IconName } from "../icons/paths";
  import { safeInvoke, type PluginShelfAction } from "../ipc";
  import { t, type I18nKey, type Lang } from "../i18n";

  function resolveIcon(name?: string, fallback: IconName = "plugin"): IconName {
    return name && name in ICON_PATHS ? (name as IconName) : fallback;
  }

  export interface ShelfItem {
    id: number;
    kind: "text" | "image" | "file";
    label: string;
    payload: string;
    mime?: string;
    thumb?: string;
    time: string;
  }

  function previewSrc(item: ShelfItem): string {
    if (item.thumb) return item.thumb;
    if (
      item.kind === "image" &&
      (item.payload.startsWith("data:image/") ||
        item.payload.startsWith("http://") ||
        item.payload.startsWith("https://"))
    ) {
      return item.payload;
    }
    return "";
  }

  interface Props {
    items: ShelfItem[];
    lang?: Lang;
    onCopyItem: (item: ShelfItem) => void;
    onRemove: (id: number) => void;
    onClear: () => void;
    onToast?: (msg: string) => void;
  }

  let { items, lang = "en", onCopyItem, onRemove, onClear, onToast }: Props = $props();
  const tr = (k: I18nKey) => t(lang, k);

  let wrapEl = $state<HTMLDivElement | null>(null);
  let menuItem = $state<ShelfItem | null>(null);
  let menuX = $state(0);
  let menuY = $state(0);
  let menuActions = $state<PluginShelfAction[]>([]);
  let loadingActions = $state(false);
  let menuSeq = 0;

  function isLocalFile(item: ShelfItem): boolean {
    return item.kind === "file" || item.payload.startsWith("/") || item.payload.startsWith("file://");
  }

  async function openItemMenu(e: MouseEvent, item: ShelfItem) {
    e.preventDefault();
    e.stopPropagation();
    const rect = wrapEl?.getBoundingClientRect();
    const rawX = rect ? e.clientX - rect.left : 12;
    const rawY = rect ? e.clientY - rect.top : 12;
    const maxW = rect ? Math.max(160, rect.width - 175) : 140;
    const maxH = rect ? Math.max(80, rect.height - 140) : 100;
    menuX = Math.max(4, Math.min(rawX, maxW));
    menuY = Math.max(4, Math.min(rawY, maxH));
    menuItem = item;
    menuActions = [];
    loadingActions = true;
    const seq = ++menuSeq;
    const acts = await safeInvoke<PluginShelfAction[]>("list_shelf_actions", {
      kind: item.kind,
      label: item.label,
      payload: item.payload,
    });
    if (seq === menuSeq && menuItem?.id === item.id) {
      menuActions = acts ?? [];
      loadingActions = false;
    }
  }

  function closeMenu() {
    menuItem = null;
    menuActions = [];
    loadingActions = false;
  }

  async function triggerShelfAction(act: PluginShelfAction) {
    const item = menuItem;
    closeMenu();
    if (!item) return;
    const res = await safeInvoke<string | null>("run_shelf_plugin_action", {
      pluginId: act.plugin_id,
      actionId: act.action_id,
      kind: item.kind,
      label: item.label,
      payload: item.payload,
    });
    if (res) onToast?.(res);
  }

  function handleDragStart(e: DragEvent, item: ShelfItem) {
    if (!e.dataTransfer) return;
    e.dataTransfer.setData("text/plain", item.payload);
    if (item.payload.startsWith("http") || item.payload.startsWith("file://")) {
      e.dataTransfer.setData("text/uri-list", item.payload);
    }
  }
</script>

<svelte:window
  onclick={() => { if (menuItem) closeMenu(); }}
  onkeydown={(e) => { if (e.key === "Escape" && menuItem) closeMenu(); }}
/>

<div class="shelf-wrap" bind:this={wrapEl}>
  <div class="shelf-head">
    <span class="title">{tr("shelf.title")} ({items.length})</span>
    {#if items.length > 0}
      <button type="button" class="clear-btn" onclick={onClear}>{tr("shelf.clear")}</button>
    {/if}
  </div>

  {#if items.length === 0}
    <div class="empty">
      <Icon name="shelf" size={20} color="#7a7368" />
      <span>{tr("shelf.empty")}</span>
    </div>
  {:else}
    <div class="shelf-grid">
      {#each items as item (item.id)}
        <div
          class="shelf-card"
          animate:flip={{ duration: 220, easing: cubicOut }}
          in:scale={{ duration: 180, start: 0.92, easing: cubicOut }}
          out:scale={{ duration: 150, start: 0.84 }}
          role="button"
          tabindex="0"
          draggable="true"
          ondragstart={(e) => handleDragStart(e, item)}
          oncontextmenu={(e) => void openItemMenu(e, item)}
          onclick={() => { if (menuItem) { closeMenu(); return; } onCopyItem(item); }}
          onkeydown={(e) => e.key === "Enter" && onCopyItem(item)}
        >
          <div class="thumb">
            {#if previewSrc(item)}
              <img src={previewSrc(item)} alt="" />
            {:else}
              <Icon name={item.kind === "image" ? "shot" : item.kind === "file" ? "notes" : "clip"} size={14} color="#89b4fa" />
            {/if}
          </div>
          <div class="meta">
            <div class="lbl">{item.label}</div>
            <div class="sub">{item.kind.toUpperCase()} · {item.time}</div>
          </div>
          <button
            type="button"
            class="del"
            aria-label="Remove item"
            onclick={(e) => { e.stopPropagation(); onRemove(item.id); }}
          >
            <Icon name="close" size={9} />
          </button>
        </div>
      {/each}
    </div>
  {/if}

  {#if menuItem}
    <div
      class="shelf-ctx"
      style:left={`${menuX}px`}
      style:top={`${menuY}px`}
      role="menu"
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => { if (e.key === "Escape") closeMenu(); }}
      oncontextmenu={(e) => { e.preventDefault(); e.stopPropagation(); }}
    >
      <button type="button" class="ctx-item" onclick={() => { const it = menuItem; closeMenu(); if (it) onCopyItem(it); }}>
        <Icon name="clip" size={11} color="#a6e3a1" />
        <span>{lang === "id" ? "Salin" : "Copy"}</span>
      </button>
      {#if isLocalFile(menuItem)}
        <button
          type="button"
          class="ctx-item"
          onclick={() => {
            const p = menuItem?.payload.replace(/^file:\/\//, "") ?? "";
            closeMenu();
            if (p) void safeInvoke("open_local_path", { path: p });
          }}
        >
          <Icon name="notes" size={11} color="#89b4fa" />
          <span>{lang === "id" ? "Buka File" : "Open"}</span>
        </button>
      {/if}
      {#if loadingActions}
        <div class="ctx-sep"></div>
        <div class="ctx-hint">{lang === "id" ? "Memuat aksi plugin..." : "Loading plugins..."}</div>
      {:else if menuActions.length > 0}
        <div class="ctx-sep"></div>
        {#each menuActions as act (`${act.plugin_id}:${act.action_id}`)}
          <button type="button" class="ctx-item" onclick={() => void triggerShelfAction(act)}>
            <Icon name={resolveIcon(act.icon, "plugin")} size={11} color={act.color || "#89b4fa"} />
            <span class="ctx-lbl">{act.label}</span>
          </button>
        {/each}
      {/if}
      <div class="ctx-sep"></div>
      <button
        type="button"
        class="ctx-item danger"
        onclick={() => { const id = menuItem?.id; closeMenu(); if (id !== undefined) onRemove(id); }}
      >
        <Icon name="close" size={11} color="#f38ba8" />
        <span>{lang === "id" ? "Hapus" : "Remove"}</span>
      </button>
    </div>
  {/if}
</div>

<style>
  .shelf-wrap { position: relative; display: flex; flex-direction: column; gap: 7px; height: 100%; }
  .shelf-head { display: flex; justify-content: space-between; align-items: center; }
  .title { font-size: 11px; font-weight: 700; color: #eae2d4; }
  .clear-btn {
    background: rgba(243, 139, 168, 0.16); border: none; color: #f38ba8; border-radius: 6px; padding: 2px 7px; font: inherit; font-size: 9px; font-weight: 700; cursor: pointer;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), background 120ms;
  }
  .clear-btn:hover { background: rgba(243, 139, 168, 0.28); }
  .clear-btn:active { transform: scale(0.91); }

  .empty {
    margin: auto; display: flex; flex-direction: column; align-items: center; gap: 6px;
    text-align: center; color: #7a7368; font-size: 10px; max-width: 240px; line-height: 1.4;
    animation: fadeIn 180ms ease-out;
  }
  @keyframes fadeIn { from { opacity: 0; transform: scale(0.96); } to { opacity: 1; transform: scale(1); } }

  .shelf-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 6px; overflow-y: auto; }
  .shelf-card {
    display: flex; align-items: center; gap: 7px; padding: 7px 8px; min-width: 0;
    background: rgba(255, 255, 255, 0.07); border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 9px; cursor: pointer;
    transition: transform 170ms cubic-bezier(0.34, 1.56, 0.64, 1), background 120ms, border-color 120ms;
  }
  .shelf-card:hover { background: rgba(255, 255, 255, 0.14); transform: translateY(-1px); }
  .shelf-card:active { transform: scale(0.95); }

  .thumb {
    width: 34px; height: 34px; border-radius: 7px; overflow: hidden; flex-shrink: 0;
    background: rgba(137, 180, 250, 0.14); display: flex; align-items: center; justify-content: center;
  }
  .thumb img { width: 100%; height: 100%; object-fit: cover; display: block; }

  .meta { flex: 1; min-width: 0; }
  .lbl { font-size: 10px; font-weight: 700; color: #eae2d4; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sub { font-size: 8px; color: #9e9689; margin-top: 1px; }

  .del {
    background: none; border: none; color: #7a7368; padding: 3px; border-radius: 5px; cursor: pointer; display: inline-flex; flex-shrink: 0;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), color 120ms, background 120ms;
  }
  .del:hover { color: #f38ba8; background: rgba(243, 139, 168, 0.16); transform: scale(1.1); }
  .del:active { transform: scale(0.85); }

  .shelf-ctx {
    position: absolute; z-index: 40; min-width: 165px; max-width: 220px;
    padding: 4px; border-radius: 10px;
    background: rgba(18, 19, 26, 0.96); border: 1px solid rgba(255, 255, 255, 0.14);
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.55);
    display: flex; flex-direction: column; gap: 2px;
    animation: fadeIn 120ms ease-out;
  }
  .ctx-item {
    display: flex; align-items: center; gap: 7px; width: 100%;
    padding: 5px 8px; border: none; border-radius: 7px; background: transparent;
    color: #eae2d4; font: inherit; font-size: 10px; font-weight: 600; text-align: left; cursor: pointer;
    transition: background 100ms;
  }
  .ctx-item:hover { background: rgba(255, 255, 255, 0.11); }
  .ctx-item.danger { color: #f38ba8; }
  .ctx-item.danger:hover { background: rgba(243, 139, 168, 0.16); }
  .ctx-lbl { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ctx-sep { height: 1px; background: rgba(255, 255, 255, 0.08); margin: 2px 4px; }
  .ctx-hint { padding: 4px 8px; font-size: 9px; color: #7a7368; }
</style>
