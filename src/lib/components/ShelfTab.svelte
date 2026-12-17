<script lang="ts">
  import { flip } from "svelte/animate";
  import { scale } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import Icon from "./Icon.svelte";
  import { t, type I18nKey, type Lang } from "../i18n";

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
  }

  let { items, lang = "en", onCopyItem, onRemove, onClear }: Props = $props();
  const tr = (k: I18nKey) => t(lang, k);

  function handleDragStart(e: DragEvent, item: ShelfItem) {
    if (!e.dataTransfer) return;
    e.dataTransfer.setData("text/plain", item.payload);
    if (item.payload.startsWith("http") || item.payload.startsWith("file://")) {
      e.dataTransfer.setData("text/uri-list", item.payload);
    }
  }
</script>

<div class="shelf-wrap">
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
          onclick={() => onCopyItem(item)}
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
</div>

<style>
  .shelf-wrap { display: flex; flex-direction: column; gap: 7px; height: 100%; }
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
</style>
