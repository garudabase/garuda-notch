<script lang="ts">
  import Icon from "./Icon.svelte";
  import { t, type I18nKey, type Lang } from "../i18n";

  export interface NotifItem {
    id: number;
    app: string;
    icon?: string;
    summary: string;
    body: string;
    time: string;
  }

  interface Props {
    items: NotifItem[];
    dnd: boolean;
    lang?: Lang;
    onToggleDnd: () => void;
    onClearAll: () => void;
    onRemove: (id: number) => void;
    onActivate: (item: NotifItem) => void;
  }

  let { items, dnd, lang = "en", onToggleDnd, onClearAll, onRemove, onActivate }: Props = $props();
  const tr = (k: I18nKey) => t(lang, k);
</script>

<div class="notif-wrap">
  <div class="notif-head">
    <span class="title">{tr("notifPage.title")} ({items.length})</span>
    <div class="head-btns">
      <button class="btn" class:dnd-on={dnd} onclick={onToggleDnd}>
        {dnd ? tr("notifPage.dndOn") : tr("notifPage.dndOff")}
      </button>
      <button class="btn" onclick={onClearAll}>{tr("notifPage.clear")}</button>
    </div>
  </div>

  <div class="notif-list">
    {#if items.length === 0}
      <div class="empty">{tr("notifPage.empty")}</div>
    {:else}
      {#each items as item (item.id)}
        <div class="notif-card" role="button" tabindex="0" onclick={() => onActivate(item)} onkeydown={(e) => e.key === "Enter" && onActivate(item)}>
          <div class="meta">
            <div class="app-row">
              {#if item.icon}
                <img class="app-icon" src={item.icon} alt="" />
              {:else}
                <span class="app-fallback"><Icon name="bell" size={10} color="#f9e2af" /></span>
              {/if}
              <span class="app">{item.app}</span>
            </div>
            <div class="right-meta">
              <span class="time">{item.time}</span>
              <button
                class="close-btn"
                aria-label="Dismiss notification"
                onclick={(e) => {
                  e.stopPropagation();
                  onRemove(item.id);
                }}
              >
                <Icon name="close" size={10} />
              </button>
            </div>
          </div>
          {#if item.summary}
            <div class="summary">{item.summary}</div>
          {/if}
          {#if item.body}
            <div class="body">{item.body}</div>
          {/if}
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .notif-wrap { display: flex; flex-direction: column; gap: 8px; height: 100%; min-height: 0; }
  .notif-head { display: flex; justify-content: space-between; align-items: center; }
  .title { font-size: 12px; font-weight: 700; }
  .head-btns { display: flex; gap: 6px; }
  .btn {
    background: rgba(255, 255, 255, 0.1);
    border: none;
    color: #eae2d4;
    border-radius: 6px;
    padding: 3px 8px;
    font: inherit;
    font-size: 10px;
    cursor: pointer;
  }
  .btn:hover { background: rgba(255, 255, 255, 0.18); }
  .btn.dnd-on { background: rgba(243, 139, 168, 0.25); color: #f38ba8; }

  .notif-list { flex: 1; overflow-y: auto; display: flex; flex-direction: column; gap: 6px; }
  .empty { text-align: center; color: #7a7368; font-size: 11px; margin: auto; }

  .notif-card {
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 9px;
    padding: 8px 10px;
    cursor: pointer;
    transition: background 120ms;
  }
  .notif-card:hover { background: rgba(255, 255, 255, 0.14); }

  .meta { display: flex; justify-content: space-between; align-items: center; font-size: 10px; margin-bottom: 3px; }
  .app-row { display: inline-flex; align-items: center; gap: 6px; min-width: 0; }
  .app-icon { width: 15px; height: 15px; border-radius: 4px; object-fit: contain; flex-shrink: 0; }
  .app-fallback { width: 15px; height: 15px; border-radius: 4px; background: rgba(249, 226, 175, 0.16); display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; }
  .app { color: #c7c5d3; font-weight: 700; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .right-meta { display: flex; align-items: center; gap: 6px; color: #7a7368; font-size: 9px; }
  .close-btn { background: none; border: none; color: #7a7368; cursor: pointer; font-size: 9px; padding: 0 2px; }
  .close-btn:hover { color: #eae2d4; }
  .summary { font-size: 11px; font-weight: 700; color: #eae2d4; }
  .body { font-size: 10px; color: #b8b0a2; }
</style>
