<script lang="ts">
  import { onMount } from "svelte";
  import { safeInvoke, type DesktopApp } from "../ipc";
  import { type Lang } from "../i18n";
  import Icon from "./Icon.svelte";
  import GarudaLogo from "./GarudaLogo.svelte";

  interface Props {
    lang?: Lang;
    terminalApp?: string;
    onClose: () => void;
    onLaunchExec: (name: string, exec: string) => void;
    onCopyResult: (val: string) => void;
  }

  let { lang = "en", terminalApp = "kitty", onClose, onLaunchExec, onCopyResult }: Props = $props();

  const RECENT_KEY = "garuda-notch-recent-apps";
  const SAMPLE_APPS: DesktopApp[] = [
    { name: "Firefox", exec: "firefox", icon: "", comment: "Browse the World Wide Web", keywords: "browser web internet" },
    { name: "Kitty", exec: "kitty", icon: "", comment: "Fast, feature-rich GPU based terminal", keywords: "terminal shell console" },
    { name: "Visual Studio Code", exec: "code", icon: "", comment: "Code Editing. Redefined.", keywords: "editor ide dev" },
    { name: "Files", exec: "nautilus", icon: "", comment: "Access and organize files", keywords: "file manager folder" },
    { name: "Spotify", exec: "spotify", icon: "", comment: "Music streaming service", keywords: "music audio player" },
    { name: "Discord", exec: "discord", icon: "", comment: "Voice and text chat", keywords: "chat voice" },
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

  const SAMPLE_BINS = ["btop", "htop", "nvim", "fastfetch", "git", "rg", "fd", "fzf", "curl", "pacman", "yay", "niri"];

  let apps = $state<DesktopApp[]>(SAMPLE_APPS);
  let pathBins = $state<string[]>(SAMPLE_BINS);
  let recentNames = $state<string[]>(loadRecent());
  let query = $state("");
  let selectedIdx = $state(0);
  let inputEl: HTMLInputElement | undefined = $state();
  let gridEl: HTMLDivElement | undefined = $state();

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

  $effect(() => {
    const idx = selectedIdx;
    const btn = gridEl?.children[idx] as HTMLElement | undefined;
    btn?.scrollIntoView({ block: "nearest" });
  });

  function colorFor(name: string): string {
    let h = 0;
    for (let i = 0; i < name.length; i++) h = (h * 31 + name.charCodeAt(i)) | 0;
    return COLORS[Math.abs(h) % COLORS.length];
  }

  function evalMath(expr: string): string | null {
    const clean = expr.trim();
    if (!clean || !/[+\-*/^%]/.test(clean)) return null;
    if (!/^[0-9+\-*/().%\s^]+$/.test(clean)) return null;
    try {
      const jsExpr = clean
        .replace(/(\d+(?:\.\d+)?)%/g, "($1/100)")
        .replace(/\^/g, "**");
      const res = Function(`"use strict"; return (${jsExpr});`)() as unknown;
      if (typeof res === "number" && Number.isFinite(res)) {
        return Number.isInteger(res) ? String(res) : String(parseFloat(res.toFixed(6)));
      }
    } catch {}
    return null;
  }

  const calcResult = $derived(evalMath(query));
  const isShellMode = $derived(query.trim().startsWith(">"));
  const shellCmd = $derived(isShellMode ? query.trim().slice(1).trim() : "");
  const filteredBins = $derived.by((): string[] => {
    if (!isShellMode) return [];
    const q = shellCmd.toLowerCase();
    if (!q) return pathBins.slice(0, 14);
    const firstWord = q.split(/\s+/)[0];
    const matches = pathBins
      .filter((b) => b.toLowerCase().includes(firstWord))
      .sort((a, b) => {
        const as = a.toLowerCase().startsWith(firstWord) ? 0 : 1;
        const bs = b.toLowerCase().startsWith(firstWord) ? 0 : 1;
        return as - bs || a.length - b.length || a.localeCompare(b);
      })
      .slice(0, 12);
    if (shellCmd.includes(" ") || (shellCmd && !matches.some((m) => m.toLowerCase() === q))) {
      return [shellCmd, ...matches.filter((m) => m !== shellCmd)].slice(0, 12);
    }
    return matches;
  });
  const webAction = $derived.by((): { label: string; url: string } | null => {
    const q = query.trim();
    if (/^https?:\/\/\S+$/i.test(q)) return { label: q, url: q };
    if (/^g\s+.+/i.test(q)) {
      const term = q.slice(2).trim();
      return { label: `Google: ${term}`, url: `https://www.google.com/search?q=${encodeURIComponent(term)}` };
    }
    return null;
  });

  function runInTerminal(cmd: string) {
    const safe = cmd.replace(/'/g, "'\\''");
    const term = (terminalApp || "kitty").trim();
    const flag =
      term === "wezterm"
        ? "start --"
        : term === "gnome-terminal"
          ? "--"
          : "-e";
    onLaunchExec(`> ${cmd}`, `${term} ${flag} sh -c '${safe}; exec \${SHELL:-bash}'`);
  }

  async function launch(app: DesktopApp) {
    const nextRecent = [app.name, ...recentNames.filter((n) => n !== app.name)].slice(0, 8);
    recentNames = nextRecent;
    try {
      localStorage.setItem(RECENT_KEY, JSON.stringify(nextRecent));
    } catch {}
    onLaunchExec(app.name, app.exec);
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      onClose();
      return;
    }
    if (e.key === "Enter") {
      e.preventDefault();
      if (calcResult !== null) {
        onCopyResult(calcResult);
        return;
      }
      if (isShellMode) {
        const chosen = filteredBins[selectedIdx] || shellCmd;
        if (chosen) runInTerminal(chosen);
        return;
      }
      if (webAction) {
        onLaunchExec(webAction.label, `xdg-open '${webAction.url.replace(/'/g, "'\\''")}'`);
        return;
      }
      const target = filtered[selectedIdx];
      if (target) void launch(target);
      return;
    }
    const len = isShellMode ? filteredBins.length : filtered.length;
    if (len === 0) return;

    const atStart = (inputEl?.selectionStart ?? 0) === 0 && (inputEl?.selectionEnd ?? 0) === 0;
    const atEnd = (inputEl?.selectionStart ?? 0) === query.length;

    if (e.key === "ArrowRight" && (query.length === 0 || atEnd)) {
      e.preventDefault();
      selectedIdx = (selectedIdx + 1) % len;
    } else if (e.key === "ArrowLeft" && (query.length === 0 || atStart)) {
      e.preventDefault();
      selectedIdx = (selectedIdx - 1 + len) % len;
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      selectedIdx = selectedIdx + 2 < len ? selectedIdx + 2 : selectedIdx % 2;
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      if (selectedIdx - 2 >= 0) {
        selectedIdx -= 2;
      } else {
        const col = selectedIdx % 2;
        const lastInCol = len - 1 - ((len - 1 - col + 2) % 2);
        selectedIdx = Math.max(0, lastInCol);
      }
    } else if (e.key === "Tab" && !e.shiftKey) {
      e.preventDefault();
      selectedIdx = (selectedIdx + 1) % len;
    } else if (e.key === "Tab" && e.shiftKey) {
      e.preventDefault();
      selectedIdx = (selectedIdx - 1 + len) % len;
    }
  }

  onMount(() => {
    setTimeout(() => inputEl?.focus(), 20);
    void safeInvoke<DesktopApp[]>("list_desktop_apps").then((res) => {
      if (res && res.length > 0) apps = res;
    });
    void safeInvoke<string[]>("list_path_bins").then((res) => {
      if (res && res.length > 0) pathBins = res;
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
      placeholder={lang === "id" ? "Cari app, hitung (25*4), > cmd, g cari..." : "Search apps, calc (25*4), > cmd, g query..."}
      bind:value={query}
      onkeydown={handleKeyDown}
    />
    <span class="kbd-hint">↵ {lang === "id" ? "Buka" : "Open"} · Esc</span>
    <button type="button" class="close-btn" onclick={onClose} aria-label="Close launcher">
      <Icon name="close" size={11} />
    </button>
  </div>

  <div class="results" onwheel={(e) => e.stopPropagation()}>
    {#if calcResult !== null}
      <button type="button" class="instant-card calc" onclick={() => onCopyResult(calcResult)}>
        <div class="inst-left">
          <span class="inst-k">{query.trim()} =</span>
          <span class="inst-v">{calcResult}</span>
        </div>
        <span class="inst-tag">↵ {lang === "id" ? "Salin" : "Copy"}</span>
      </button>
    {:else if isShellMode}
      {#if filteredBins.length === 0}
        <div class="empty">{lang === "id" ? "Ketik perintah terminal..." : "Type a terminal command..."}</div>
      {:else}
        <div class="app-grid" bind:this={gridEl}>
          {#each filteredBins as bin, i (bin)}
            <button
              type="button"
              class="app-card bin-card"
              class:selected={i === selectedIdx}
              onmouseenter={() => (selectedIdx = i)}
              onclick={() => runInTerminal(bin)}
            >
              <span class="app-badge bin-ico">&gt;_</span>
              <div class="app-meta">
                <div class="app-name mono">{bin}</div>
                <div class="app-sub">{lang === "id" ? "Jalankan di Terminal" : "Run in Terminal"}</div>
              </div>
              {#if i === selectedIdx}
                <span class="enter-tag">↵</span>
              {/if}
            </button>
          {/each}
        </div>
      {/if}
    {:else if webAction}
      <button type="button" class="instant-card web" onclick={() => onLaunchExec(webAction.label, `xdg-open '${webAction.url.replace(/'/g, "'\\''")}'`)}>
        <div class="inst-left">
          <span class="inst-k">{lang === "id" ? "Buka di Browser" : "Open in Browser"}</span>
          <span class="inst-v">{webAction.label}</span>
        </div>
        <span class="inst-tag">↵ Open</span>
      </button>
    {:else if filtered.length === 0}
      <div class="empty">{lang === "id" ? "Aplikasi tidak ditemukan" : "No matching apps"}</div>
    {:else}
      <div class="app-grid" bind:this={gridEl}>
        {#each filtered as app, i (app.name)}
          <button
            type="button"
            class="app-card"
            class:selected={i === selectedIdx}
            onmouseenter={() => (selectedIdx = i)}
            onclick={() => void launch(app)}
          >
            {#if app.icon}
              <img class="app-icon" src={app.icon} alt="" />
            {:else}
              <span class="app-badge" style:background={`${colorFor(app.name)}24`} style:color={colorFor(app.name)}>
                {app.name.slice(0, 1).toUpperCase()}
              </span>
            {/if}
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
  .app-icon {
    width: 28px; height: 28px; border-radius: 7px; object-fit: contain; flex-shrink: 0;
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

  .instant-card {
    width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 12px;
    padding: 14px 16px; border-radius: 12px; text-align: left; font: inherit; cursor: pointer;
    background: rgba(137, 180, 250, 0.14); border: 1px solid rgba(137, 180, 250, 0.38);
    color: #eae2d4; transition: background 120ms;
  }
  .instant-card.calc { background: rgba(166, 227, 161, 0.14); border-color: rgba(166, 227, 161, 0.4); }
  .bin-ico { background: rgba(203, 166, 247, 0.18); color: #cba6f7; font-family: monospace; font-size: 11px; }
  .app-name.mono { font-family: monospace; }
  .instant-card:hover { filter: brightness(1.12); }
  .inst-left { display: flex; flex-direction: column; gap: 3px; min-width: 0; }
  .inst-k { font-size: 10px; color: #9e9689; font-weight: 600; }
  .inst-v { font-size: 20px; font-weight: 800; color: #ffffff; font-variant-numeric: tabular-nums; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .inst-tag { font-size: 10px; font-weight: 700; color: #a6e3a1; flex-shrink: 0; }
</style>
