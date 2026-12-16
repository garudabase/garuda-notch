<script lang="ts">
  import { onMount } from "svelte";
  import { safeInvoke, type DesktopApp } from "../ipc";
  import { type Lang } from "../i18n";
  import Icon from "./Icon.svelte";
  import GarudaLogo from "./GarudaLogo.svelte";

  interface Props {
    lang?: Lang;
    onClose: () => void;
    onLaunched: (appName: string) => void;
  }

  let { lang = "en", onClose, onLaunched }: Props = $props();

  const RECENT_KEY = "garuda-notch-recent-apps";
  const SAMPLE_APPS: DesktopApp[] = [
    { name: "Firefox", exec: "firefox", comment: "Browse the World Wide Web", keywords: "browser web internet" },
    { name: "Kitty", exec: "kitty", comment: "Fast, feature-rich GPU based terminal", keywords: "terminal shell console" },
    { name: "Visual Studio Code", exec: "code", comment: "Code Editing. Redefined.", keywords: "editor ide dev" },
    { name: "Files", exec: "nautilus", comment: "Access and organize files", keywords: "file manager folder" },
    { name: "Spotify", exec: "spotify", comment: "Music streaming service", keywords: "music audio player" },
    { name: "Discord", exec: "discord", comment: "Voice and text chat", keywords: "chat voice" },
  ];

  const COLORS = ["#89b4fa", "#a6e3a1", "#cba6f7", "#fab387", "#94e2d5", "#f38ba8", "#f9e2af"];

  function loadRecent(): string[] {
    try {
      const raw = localStorage.getItem(RECENT_KEY);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) return parsed;
      }
    } catch {}
    return [];
  }

  let apps = $state<DesktopApp[]>(SAMPLE_APPS);
  let recentNames = $state<string[]>(loadRecent());
  let query = $state("");
  let selectedIdx = $state(0);
  let inputEl: HTMLInputElement | undefined = $state();

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) {
      const recentSet = new Map(recentNames.map((n, i) => [n.toLowerCase(), i]));
      return [...apps]
        .sort((a, b) => {
          const ra = recentSet.get(a.name.toLowerCase()) ?? 999;
          const rb = recentSet.get(b.name.toLowerCase()) ?? 999;
          if (ra !== rb) return ra - rb;
          return a.name.localeCompare(b.name);
        })
        .slice(0, 12);
    }
    return apps
      .map((app) => {
        const n = app.name.toLowerCase();
        const c = app.comment.toLowerCase();
        const k = app.keywords.toLowerCase();
        let score = 0;
        if (n === q) score = 100;
        else if (n.startsWith(q)) score = 80;
        else if (n.includes(q)) score = 60;
        else if (k.includes(q)) score = 40;
        else if (c.includes(q)) score = 20;
        return { app, score };
      })
      .filter((x) => x.score > 0)
      .sort((a, b) => b.score - a.score || a.app.name.localeCompare(b.app.name))
      .slice(0, 12)
      .map((x) => x.app);
  });

  $effect(() => {
    void query;
    selectedIdx = 0;
  });

  function colorFor(name: string): string {
    let h = 0;
    for (let i = 0; i < name.length; i++) h = (h * 31 + name.charCodeAt(i)) | 0;
    return COLORS[Math.abs(h) % COLORS.length];
  }

  async function launch(app: DesktopApp) {
    const nextRecent = [app.name, ...recentNames.filter((n) => n !== app.name)].slice(0, 8);
    recentNames = nextRecent;
    try {
      localStorage.setItem(RECENT_KEY, JSON.stringify(nextRecent));
    } catch {}
    await safeInvoke("launch_desktop_app", { exec: app.exec });
    onLaunched(app.name);
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      onClose();
      return;
    }
    if (e.key === "ArrowDown" || (e.key === "Tab" && !e.shiftKey)) {
      e.preventDefault();
      if (filtered.length > 0) selectedIdx = (selectedIdx + 1) % filtered.length;
    } else if (e.key === "ArrowUp" || (e.key === "Tab" && e.shiftKey)) {
      e.preventDefault();
      if (filtered.length > 0) selectedIdx = (selectedIdx - 1 + filtered.length) % filtered.length;
    } else if (e.key === "Enter") {
      e.preventDefault();
      const target = filtered[selectedIdx];
      if (target) void launch(target);
    }
  }

  onMount(() => {
    setTimeout(() => inputEl?.focus(), 20);
    void safeInvoke<DesktopApp[]>("list_desktop_apps").then((res) => {
      if (res && res.length > 0) apps = res;
    });
  });
</script>

<div class="launcher-wrap">
  <div class="search-bar">
    <GarudaLogo size={13} />
    <Icon name="search" size={13} color="#89b4fa" />
    <input
      bind:this={inputEl}
      class="search-in"
      type="text"
      placeholder={lang === "id" ? "Cari aplikasi..." : "Search apps..."}
      bind:value={query}
      onkeydown={handleKeyDown}
    />
    <span class="kbd-hint">↵ {lang === "id" ? "Buka" : "Open"} · Esc</span>
    <button type="button" class="close-btn" onclick={onClose} aria-label="Close launcher">
      <Icon name="close" size={11} />
    </button>
  </div>

  <div class="results" onwheel={(e) => e.stopPropagation()}>
    {#if filtered.length === 0}
      <div class="empty">{lang === "id" ? "Aplikasi tidak ditemukan" : "No matching apps"}</div>
    {:else}
      <div class="app-grid">
        {#each filtered as app, i (app.name)}
          <button
            type="button"
            class="app-card"
            class:selected={i === selectedIdx}
            onmouseenter={() => (selectedIdx = i)}
            onclick={() => void launch(app)}
          >
            <span class="app-badge" style:background={`${colorFor(app.name)}24`} style:color={colorFor(app.name)}>
              {app.name.slice(0, 1).toUpperCase()}
            </span>
            <div class="app-meta">
              <div class="app-name">{app.name}</div>
              {#if app.comment}
                <div class="app-sub">{app.comment}</div>
              {/if}
            </div>
            {#if i === selectedIdx}
              <span class="enter-tag">↵</span>
            {/if}
          </button>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .launcher-wrap {
    width: 616px; height: 274px;
    display: flex; flex-direction: column; gap: 8px; padding: 4px 0 6px;
    animation: fadeIn 140ms ease-out;
  }
  @keyframes fadeIn { from { opacity: 0; transform: translateY(-4px); } to { opacity: 1; transform: translateY(0); } }

  .search-bar {
    display: flex; align-items: center; gap: 8px;
    background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(137, 180, 250, 0.35);
    border-radius: 11px; padding: 7px 10px;
  }
  .search-in {
    flex: 1; min-width: 0; background: transparent; border: none; outline: none;
    color: #eae2d4; font: inherit; font-size: 12.5px; font-weight: 600;
  }
  .search-in::placeholder { color: #7a7368; }
  .kbd-hint { font-size: 9px; color: #7a7368; font-weight: 600; flex-shrink: 0; }
  .close-btn {
    width: 22px; height: 22px; border-radius: 7px; border: none;
    background: rgba(255, 255, 255, 0.08); color: #9e9689; cursor: pointer;
    display: inline-flex; align-items: center; justify-content: center;
  }
  .close-btn:hover { background: rgba(243, 139, 168, 0.2); color: #f38ba8; }

  .results {
    flex: 1; min-height: 0; overflow-y: auto; overflow-x: hidden;
    scrollbar-width: thin; scrollbar-color: rgba(255, 255, 255, 0.16) transparent;
  }
  .empty { height: 100%; display: flex; align-items: center; justify-content: center; color: #7a7368; font-size: 11px; }

  .app-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 6px; }
  .app-card {
    display: flex; align-items: center; gap: 9px; padding: 8px 10px; text-align: left;
    background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 10px; color: #eae2d4; font: inherit; cursor: pointer;
    transition: background 110ms, border-color 110ms; min-width: 0;
  }
  .app-card.selected {
    background: rgba(137, 180, 250, 0.16); border-color: rgba(137, 180, 250, 0.45);
  }
  .app-badge {
    width: 28px; height: 28px; border-radius: 8px; flex-shrink: 0;
    display: inline-flex; align-items: center; justify-content: center;
    font-size: 13px; font-weight: 800;
  }
  .app-meta { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 1px; }
  .app-name { font-size: 11px; font-weight: 700; color: #eae2d4; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .app-sub { font-size: 9px; color: #9e9689; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .enter-tag { font-size: 10px; font-weight: 700; color: #89b4fa; flex-shrink: 0; }
</style>
