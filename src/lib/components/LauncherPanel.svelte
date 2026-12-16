<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import {
    safeInvoke,
    type ClipItem,
    type DesktopApp,
    type FileEntry,
    type LauncherModeId,
    type SnippetItem,
  } from "../ipc";
  import { convertUnit } from "../tools";
  import { EMOJIS, EMOJI_CATS, emojiLabel, type EmojiCat } from "../emojis";
  import { TR_LANGS } from "../languages";
  import { type Lang } from "../i18n";
  import type { IconName } from "../icons/paths";
  import Icon from "./Icon.svelte";

  export type LauncherMode = LauncherModeId;

  export type QuickActionId =
    | "lock"
    | "sleep"
    | "reboot"
    | "poweroff"
    | "dnd"
    | "caffeine"
    | "shot"
    | "clip"
    | "mixer"
    | "settings"
    | "tools";

  interface Props {
    mode?: LauncherMode;
    enabledModes?: LauncherMode[];
    enableCalc?: boolean;
    enableActions?: boolean;
    enableTerminal?: boolean;
    enableWeb?: boolean;
    enableSnippets?: boolean;
    enableAi?: boolean;
    lang?: Lang;
    terminalApp?: string;
    aiModel?: string;
    onModeChange: (next: LauncherMode) => void;
    onClose: () => void;
    onLaunchExec: (name: string, exec: string) => void;
    onCopyResult: (val: string) => void;
    onQuickAction: (action: QuickActionId) => void;
  }

  let {
    mode = "apps",
    enabledModes = ["apps", "emoji", "translate", "clipboard", "files"],
    enableCalc = true,
    enableActions = true,
    enableTerminal = true,
    enableWeb = true,
    enableSnippets = true,
    enableAi = false,
    lang = "en",
    terminalApp = "kitty",
    aiModel = "gemini-2.5-flash",
    onModeChange,
    onClose,
    onLaunchExec,
    onCopyResult,
    onQuickAction,
  }: Props = $props();

  const QUICK_ACTIONS: Array<{ id: QuickActionId; cmd: string; label: string; icon: IconName; color: string }> = [
    { id: "lock", cmd: "!lock", label: "Lock Screen", icon: "lock", color: "#89b4fa" },
    { id: "sleep", cmd: "!sleep", label: "Suspend / Sleep", icon: "moon", color: "#cba6f7" },
    { id: "shot", cmd: "!shot", label: "Take Screenshot", icon: "shot", color: "#94e2d5" },
    { id: "dnd", cmd: "!dnd", label: "Toggle Do Not Disturb", icon: "bell", color: "#f38ba8" },
    { id: "caffeine", cmd: "!caffeine", label: "Toggle Caffeine", icon: "caffeine", color: "#f9e2af" },
    { id: "clip", cmd: "!clip", label: "Open Clipboard", icon: "clip", color: "#74c7ec" },
    { id: "mixer", cmd: "!mixer", label: "Open Audio & Mixer", icon: "sliders", color: "#cba6f7" },
    { id: "tools", cmd: "!tools", label: "Open Developer Tools", icon: "tools", color: "#a6e3a1" },
    { id: "settings", cmd: "!settings", label: "Open Settings", icon: "settings", color: "#a6e3a1" },
    { id: "reboot", cmd: "!reboot", label: "Reboot System", icon: "reboot", color: "#fab387" },
    { id: "poweroff", cmd: "!poweroff", label: "Shut Down", icon: "power", color: "#f38ba8" },
  ];

  const RECENT_KEY = "garuda-notch-recent-apps";
  const RECENT_EMOJI_KEY = "garuda-notch-recent-emojis";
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
  const SAMPLE_SNIPPETS: SnippetItem[] = [
    { id: "s1", title: "Docker Prune Unused", content: "docker system prune -af --volumes", tags: "docker clean" },
    { id: "s2", title: "Git Undo Last Commit (Soft)", content: "git reset --soft HEAD~1", tags: "git undo" },
    { id: "s3", title: "Check Listening TCP Ports", content: "ss -tlnp", tags: "net port" },
    { id: "s4", title: "Copy Public SSH Key", content: "wl-copy < ~/.ssh/id_ed25519.pub", tags: "ssh key" },
  ];

  let apps = $state<DesktopApp[]>(SAMPLE_APPS);
  let pathBins = $state<string[]>(SAMPLE_BINS);
  let snippets = $state<SnippetItem[]>(SAMPLE_SNIPPETS);
  let addingSnippet = $state(false);
  let newSnipTitle = $state("");
  let newSnipContent = $state("");
  let newSnipTags = $state("");
  let aiAnswer = $state("");
  let aiPromptShown = $state("");
  let aiLoading = $state(false);
  let aiError = $state("");

  async function runAskAi(promptText: string) {
    const clean = promptText.trim();
    if (!clean) return;
    aiPromptShown = clean;
    aiAnswer = "";
    aiError = "";
    aiLoading = true;
    try {
      const res = await invoke<string>("ask_ai", { prompt: clean });
      aiAnswer = res;
    } catch (e) {
      aiError = String(e);
    } finally {
      aiLoading = false;
    }
  }

  function clearAiView() {
    aiAnswer = "";
    aiError = "";
    aiPromptShown = "";
    aiLoading = false;
    inputEl?.focus();
  }
  let clipItems = $state<ClipItem[]>([]);
  let clipLoaded = $state(false);
  let fileItems = $state<FileEntry[]>([]);
  let filesLoading = $state(false);
  let filesTimer: ReturnType<typeof setTimeout> | undefined;
  let recentNames = $state<string[]>(loadRecent());
  let emojiCat = $state<"all" | "recent" | EmojiCat>("all");
  let recentEmojis = $state<string[]>(
    (() => {
      try {
        const raw = localStorage.getItem(RECENT_EMOJI_KEY);
        const parsed = raw ? JSON.parse(raw) : [];
        return Array.isArray(parsed) ? parsed : [];
      } catch {
        return [];
      }
    })(),
  );
  let query = $state("");
  let selectedIdx = $state(0);
  let inputEl: HTMLInputElement | undefined = $state();
  let gridEl: HTMLDivElement | undefined = $state();

  // Translate state
  const TR_LANG_KEY = "garuda-notch-tr-langs";

  function loadTrLangs(): { from: string; to: string } {
    try {
      const raw = localStorage.getItem(TR_LANG_KEY);
      if (raw) {
        const parsed = JSON.parse(raw) as { from?: string; to?: string };
        if (parsed.from && parsed.to) return { from: parsed.from, to: parsed.to };
      }
    } catch {}
    return { from: "auto", to: "en" };
  }

  const initTr = loadTrLangs();
  let trFrom = $state(initTr.from);
  let trTo = $state(initTr.to);
  let trPick = $state<"from" | "to" | null>(null);
  let langQuery = $state("");
  let langInputEl: HTMLInputElement | undefined = $state();
  let trDetected = $state("");

  const filteredLangs = $derived.by(() => {
    const q = langQuery.trim().toLowerCase();
    if (!q) return TR_LANGS;
    return TR_LANGS.filter(
      (l) =>
        l.label.toLowerCase().includes(q) ||
        l.code.toLowerCase().includes(q) ||
        (l.k?.toLowerCase().includes(q) ?? false),
    );
  });

  function openLangPicker(side: "from" | "to") {
    if (trPick === side) {
      trPick = null;
      inputEl?.focus();
      return;
    }
    trPick = side;
    langQuery = "";
    setTimeout(() => langInputEl?.focus(), 15);
  }

  function pickTrLang(code: string) {
    if (trPick === "from") saveTrLangs(code, trTo);
    else if (trPick === "to") saveTrLangs(trFrom, code);
    trPick = null;
    langQuery = "";
    inputEl?.focus();
  }

  function langLabel(code: string): string {
    if (code === "auto") return trDetected ? `✨ Auto (${trDetected})` : "✨ Auto";
    return TR_LANGS.find((l) => l.code === code)?.label ?? code.toUpperCase();
  }
  let trOut = $state("");
  let trLoading = $state(false);
  let trErr = $state("");
  let trTimer: ReturnType<typeof setTimeout> | undefined;

  function saveTrLangs(from: string, to: string) {
    trFrom = from;
    trTo = to;
    try {
      localStorage.setItem(TR_LANG_KEY, JSON.stringify({ from, to }));
    } catch {}
  }

  function swapTrLangs() {
    const src = trFrom === "auto" ? trDetected || (trTo === "en" ? "id" : "en") : trFrom;
    if (src === trTo) return;
    saveTrLangs(trTo, src);
  }

  const filteredEmojis = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (q) {
      return EMOJIS.filter((item) => item.k.includes(q) || item.e === q);
    }
    if (emojiCat === "recent") {
      const map = new Map(EMOJIS.map((item) => [item.e, item]));
      return recentEmojis.map((e) => map.get(e) ?? { e, c: "smileys" as EmojiCat, k: e });
    }
    if (emojiCat !== "all") {
      return EMOJIS.filter((item) => item.c === emojiCat);
    }
    const recMap = new Map(recentEmojis.map((e, i) => [e, i]));
    return [...EMOJIS].sort((a, b) => (recMap.get(a.e) ?? 999) - (recMap.get(b.e) ?? 999));
  });

  $effect(() => {
    const curMode = mode;
    query = "";
    selectedIdx = 0;
    trOut = "";
    trErr = "";
    trPick = null;
    aiAnswer = "";
    aiError = "";
    aiPromptShown = "";
    aiLoading = false;
    if (curMode === "clipboard") {
      void safeInvoke<ClipItem[]>("list_clipboard").then((res) => {
        if (res) clipItems = res;
        clipLoaded = true;
      });
    }
    setTimeout(() => inputEl?.focus(), 15);
  });

  const filteredClips = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) return clipItems.slice(0, 16);
    return clipItems.filter((c) => c.preview.toLowerCase().includes(q)).slice(0, 16);
  });

  $effect(() => {
    if (mode !== "files") return;
    const q = query.trim();
    if (filesTimer) clearTimeout(filesTimer);
    filesLoading = true;
    filesTimer = setTimeout(async () => {
      const res = await safeInvoke<FileEntry[]>("search_local_files", { query: q });
      if (res) {
        fileItems = res;
      } else {
        fileItems = [
          { name: "garuda-notch", path: "/home/supardi/Projects/garuda-notch", is_dir: true },
          { name: "dotfiles", path: "/home/supardi/Projects/dotfiles", is_dir: true },
          { name: "README.md", path: "/home/supardi/Projects/garuda-notch/README.md", is_dir: false },
        ].filter((f) => !q || f.name.toLowerCase().includes(q.toLowerCase()));
      }
      filesLoading = false;
    }, 180);
  });

  async function pickClipItem(item: ClipItem) {
    const ok = await safeInvoke("activate_clipboard_item", { id: item.id });
    if (ok === null && !item.is_binary) {
      await navigator.clipboard?.writeText(item.preview).catch(() => {});
    }
    onCopyResult(item.is_binary ? "Image" : item.preview.slice(0, 32));
  }

  function openFileEntry(item: FileEntry) {
    onLaunchExec(item.name, `xdg-open '${item.path.replace(/'/g, "'\\''")}'`);
  }

  function shortPath(p: string): string {
    return p.replace(/^\/home\/[^/]+/, "~");
  }

  $effect(() => {
    if (mode !== "translate") return;
    const text = query.trim();
    const sl = trFrom;
    const tl = trTo;
    if (trTimer) clearTimeout(trTimer);
    if (!text) {
      trOut = "";
      trErr = "";
      trDetected = "";
      trLoading = false;
      return;
    }
    trLoading = true;
    trErr = "";
    trTimer = setTimeout(async () => {
      try {
        const res = await fetch(
          `https://translate.googleapis.com/translate_a/single?client=gtx&sl=${encodeURIComponent(sl)}&tl=${encodeURIComponent(tl)}&dt=t&q=${encodeURIComponent(text)}`,
        );
        const data = (await res.json()) as [Array<[string]>, unknown, string?];
        const joined = Array.isArray(data?.[0]) ? data[0].map((seg) => seg[0]).join("") : "";
        if (typeof data?.[2] === "string") trDetected = data[2];
        if (joined) {
          trOut = joined;
        } else {
          trErr = "Translation unavailable";
        }
      } catch {
        trErr = "Network error";
      } finally {
        trLoading = false;
      }
    }, 320);
  });

  function pickEmoji(emoji: string) {
    const next = [emoji, ...recentEmojis.filter((e) => e !== emoji)].slice(0, 16);
    recentEmojis = next;
    try {
      localStorage.setItem(RECENT_EMOJI_KEY, JSON.stringify(next));
    } catch {}
    onCopyResult(emoji);
  }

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

  const calcResult = $derived(enableCalc ? evalMath(query) : null);
  const unitResult = $derived(enableCalc ? convertUnit(query) : null);
  const isActionMode = $derived(enableActions && query.trim().startsWith("!"));
  const filteredActions = $derived.by(() => {
    if (!isActionMode) return [];
    const q = query.trim().slice(1).trim().toLowerCase();
    if (!q) return QUICK_ACTIONS;
    return QUICK_ACTIONS.filter(
      (a) => a.id.includes(q) || a.label.toLowerCase().includes(q) || a.cmd.includes(q),
    );
  });
  const isSnippetMode = $derived(enableSnippets && query.trim().startsWith(";"));
  const filteredSnippets = $derived.by(() => {
    if (!isSnippetMode) return [];
    const q = query.trim().slice(1).trim().toLowerCase();
    if (!q) return snippets;
    return snippets.filter(
      (s) =>
        s.title.toLowerCase().includes(q) ||
        s.content.toLowerCase().includes(q) ||
        s.tags.toLowerCase().includes(q),
    );
  });

  async function addSnippet(e: SubmitEvent) {
    e.preventDefault();
    const title = newSnipTitle.trim();
    const content = newSnipContent.trim();
    if (!title || !content) return;
    const item: SnippetItem = {
      id: `s-${Date.now()}`,
      title,
      content,
      tags: newSnipTags.trim(),
    };
    const next = [item, ...snippets];
    snippets = next;
    await safeInvoke("save_snippets", { items: next });
    newSnipTitle = "";
    newSnipContent = "";
    newSnipTags = "";
    addingSnippet = false;
    inputEl?.focus();
  }

  async function removeSnippet(id: string) {
    const next = snippets.filter((s) => s.id !== id);
    snippets = next;
    await safeInvoke("save_snippets", { items: next });
  }

  const isShellMode = $derived(enableTerminal && query.trim().startsWith(">"));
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
  const isAiPrefix = $derived(enableAi && query.trim().startsWith("?"));
  const aiPrefixPrompt = $derived(isAiPrefix ? query.trim().slice(1).trim() : "");
  const hasFallbackChoices = $derived(
    mode === "apps" &&
      query.trim().length > 0 &&
      !isAiPrefix &&
      unitResult === null &&
      calcResult === null &&
      !isActionMode &&
      !isSnippetMode &&
      !isShellMode &&
      !webAction &&
      filtered.length === 0,
  );
  const webAction = $derived.by((): { label: string; url: string } | null => {
    if (!enableWeb) return null;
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
      if (mode === "translate") {
        if (trOut) onCopyResult(trOut);
        return;
      }
      if (mode === "emoji") {
        const chosen = filteredEmojis[selectedIdx];
        if (chosen) pickEmoji(chosen.e);
        return;
      }
      if (mode === "clipboard") {
        const chosen = filteredClips[selectedIdx];
        if (chosen) void pickClipItem(chosen);
        return;
      }
      if (mode === "files") {
        const chosen = fileItems[selectedIdx];
        if (chosen) openFileEntry(chosen);
        return;
      }
      if (unitResult !== null) {
        onCopyResult(unitResult.result);
        return;
      }
      if (calcResult !== null) {
        onCopyResult(calcResult);
        return;
      }
      if (isActionMode) {
        const chosen = filteredActions[selectedIdx];
        if (chosen) onQuickAction(chosen.id);
        return;
      }
      if (isSnippetMode) {
        const chosen = filteredSnippets[selectedIdx];
        if (chosen) onCopyResult(chosen.content);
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
      if (aiAnswer) {
        onCopyResult(aiAnswer);
        return;
      }
      if (isAiPrefix) {
        if (aiPrefixPrompt) void runAskAi(aiPrefixPrompt);
        return;
      }
      if (hasFallbackChoices) {
        const q = query.trim();
        if (!enableAi || selectedIdx === 0) {
          const url = `https://www.google.com/search?q=${encodeURIComponent(q)}`;
          onLaunchExec(`Google: ${q}`, `xdg-open '${url.replace(/'/g, "'\\''")}'`);
        } else {
          void runAskAi(q);
        }
        return;
      }
      const target = filtered[selectedIdx];
      if (target) void launch(target);
      return;
    }

    if (mode === "translate") {
      if (e.key === "Tab") {
        e.preventDefault();
        swapTrLangs();
      }
      return;
    }

    const cols = mode === "emoji" ? 6 : 2;
    const len =
      mode === "emoji"
        ? filteredEmojis.length
        : mode === "clipboard"
          ? filteredClips.length
          : mode === "files"
            ? fileItems.length
            : isActionMode
              ? filteredActions.length
              : isSnippetMode
                ? filteredSnippets.length
                : isShellMode
                  ? filteredBins.length
                  : hasFallbackChoices
                    ? (enableAi ? 2 : 1)
                    : filtered.length;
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
      selectedIdx = selectedIdx + cols < len ? selectedIdx + cols : selectedIdx % cols;
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      if (selectedIdx - cols >= 0) {
        selectedIdx -= cols;
      } else {
        const col = selectedIdx % cols;
        const lastInCol = len - 1 - ((len - 1 - col + cols) % cols);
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
    void safeInvoke<SnippetItem[]>("list_snippets").then((res) => {
      if (res) snippets = res;
    });
  });
</script>

<div class="launcher-wrap">
  <div class="search-bar">
    <Icon name="search" size={13} color="var(--accent, #89b4fa)" />
    <input
      bind:this={inputEl}
      class="search-in"
      type="text"
      placeholder={mode === "emoji"
        ? lang === "id"
          ? "Cari emoji (mis. api, ketawa, roket, kopi)..."
          : "Search emoji (e.g. fire, laugh, rocket, coffee)..."
        : mode === "translate"
          ? lang === "id"
            ? "Ketik teks untuk diterjemahkan... (Tab: tukar bahasa)"
            : "Type text to translate... (Tab: swap languages)"
          : mode === "clipboard"
            ? lang === "id"
              ? "Cari riwayat clipboard..."
              : "Search clipboard history..."
            : mode === "files"
              ? lang === "id"
                ? "Cari file di Projects / Downloads / Docs..."
                : "Search files in Projects / Downloads / Docs..."
              : lang === "id"
                ? (enableAi ? "Cari app, ?ai, !aksi, > cmd, ;snip, 25*4..." : "Cari app, !aksi, > cmd, ;snip, 25*4...")
                : (enableAi ? "Search apps, ?ai, !action, > cmd, ;snip, 25*4..." : "Search apps, !action, > cmd, ;snip, 25*4...")}
      bind:value={query}
      onkeydown={handleKeyDown}
    />
    <div class="mode-pills">
      {#each enabledModes as m (m)}
        <button type="button" class:active={mode === m} onclick={() => onModeChange(m)}>
          {m === "apps"
            ? "Apps"
            : m === "emoji"
              ? "Emoji"
              : m === "translate"
                ? lang === "id" ? "Terjemah" : "Translate"
                : m === "clipboard"
                  ? "Clip"
                  : "Files"}
        </button>
      {/each}
    </div>
    <button type="button" class="close-btn" onclick={onClose} aria-label="Close launcher">
      <Icon name="close" size={11} />
    </button>
  </div>

  <div class="results" onwheel={(e) => e.stopPropagation()}>
    {#if mode === "emoji"}
      <div class="emoji-cats">
        {#each EMOJI_CATS as cat (cat.id)}
          <button
            type="button"
            class="ecat-btn"
            class:active={emojiCat === cat.id}
            onclick={() => { emojiCat = cat.id; selectedIdx = 0; inputEl?.focus(); }}
          >{cat.label}</button>
        {/each}
      </div>
      {#if filteredEmojis.length === 0}
        <div class="empty">{lang === "id" ? "Emoji tidak ditemukan" : "No matching emoji"}</div>
      {:else}
        <div class="emoji-grid" bind:this={gridEl}>
          {#each filteredEmojis as item, i (item.e)}
            <button
              type="button"
              class="emoji-btn"
              class:selected={i === selectedIdx}
              title={item.k}
              onmouseenter={() => (selectedIdx = i)}
              onclick={() => pickEmoji(item.e)}
            >
              <span class="emoji-ch">{item.e}</span>
              <span class="emoji-lbl">{emojiLabel(item)}</span>
            </button>
          {/each}
        </div>
      {/if}
    {:else if mode === "translate"}
      <div class="tr-wrap">
        <div class="tr-bar">
          <div class="tr-selects">
            <button
              type="button"
              class="tr-sel"
              class:active={trPick === "from"}
              onclick={() => openLangPicker("from")}
            >{langLabel(trFrom)} ▾</button>
            <button type="button" class="tr-swap-btn" onclick={swapTrLangs} title="Swap languages (Tab)">⇄</button>
            <button
              type="button"
              class="tr-sel"
              class:active={trPick === "to"}
              onclick={() => openLangPicker("to")}
            >{langLabel(trTo)} ▾</button>
          </div>
          <span class="tr-hint">Google Translate · ↵ {lang === "id" ? "Salin" : "Copy"}</span>
        </div>

        {#if trPick}
          <div class="lang-search-row">
            <Icon name="search" size={11} color="#9e9689" />
            <input
              bind:this={langInputEl}
              class="lang-search-in"
              type="text"
              placeholder={lang === "id"
                ? "Cari dari 100+ bahasa (mis. jawa, sunda, rusia, korea, ar)..."
                : "Search 100+ languages (e.g. javanese, russian, korean, ar)..."}
              bind:value={langQuery}
              onkeydown={(e) => {
                if (e.key === "Escape") {
                  e.preventDefault();
                  e.stopPropagation();
                  trPick = null;
                  inputEl?.focus();
                } else if (e.key === "Enter") {
                  e.preventDefault();
                  const first = filteredLangs[0];
                  if (first) pickTrLang(first.code);
                }
              }}
            />
          </div>
          <div class="lang-grid">
            {#if trPick === "from" && (!langQuery.trim() || "auto detect".includes(langQuery.trim().toLowerCase()))}
              <button
                type="button"
                class="lang-chip"
                class:selected={trFrom === "auto"}
                onclick={() => pickTrLang("auto")}
              >✨ Auto</button>
            {/if}
            {#each filteredLangs as l (l.code)}
              <button
                type="button"
                class="lang-chip"
                class:selected={(trPick === "from" ? trFrom : trTo) === l.code}
                onclick={() => pickTrLang(l.code)}
              >{l.label}</button>
            {/each}
          </div>
          {#if filteredLangs.length === 0}
            <div class="empty">{lang === "id" ? "Bahasa tidak ditemukan" : "No matching language"}</div>
          {/if}
        {:else if !query.trim()}
          <div class="empty">{lang === "id" ? "Mulai ketik kalimat di atas untuk menerjemahkan..." : "Start typing above to translate..."}</div>
        {:else if trLoading}
          <div class="empty">{lang === "id" ? "Menerjemahkan..." : "Translating..."}</div>
        {:else if trErr}
          <div class="empty err">{trErr}</div>
        {:else if trOut}
          <button type="button" class="tr-card" onclick={() => onCopyResult(trOut)}>
            <div class="tr-out">{trOut}</div>
            <span class="inst-tag">↵ {lang === "id" ? "Salin" : "Copy"}</span>
          </button>
        {/if}
      </div>
    {:else if mode === "clipboard"}
      {#if !clipLoaded}
        <div class="empty">{lang === "id" ? "Memuat clipboard..." : "Loading clipboard..."}</div>
      {:else if filteredClips.length === 0}
        <div class="empty">{lang === "id" ? "Clipboard kosong" : "Clipboard is empty"}</div>
      {:else}
        <div class="app-grid" bind:this={gridEl}>
          {#each filteredClips as item, i (item.id)}
            <button
              type="button"
              class="app-card"
              class:selected={i === selectedIdx}
              onmouseenter={() => (selectedIdx = i)}
              onclick={() => void pickClipItem(item)}
            >
              {#if item.is_binary && item.thumb}
                <img class="app-icon" src={item.thumb} alt="" />
              {:else}
                <span class="app-badge" style="background:rgba(203,166,247,0.18);color:#cba6f7;">
                  <Icon name={item.is_binary ? "shot" : "clip"} size={13} color="#cba6f7" />
                </span>
              {/if}
              <div class="app-meta">
                <div class="app-name">{item.preview}</div>
                <div class="app-sub">{item.is_binary ? "Image" : "Text"}</div>
              </div>
              {#if i === selectedIdx}
                <span class="enter-tag">↵</span>
              {/if}
            </button>
          {/each}
        </div>
      {/if}
    {:else if mode === "files"}
      {#if filesLoading}
        <div class="empty">{lang === "id" ? "Mencari file..." : "Searching files..."}</div>
      {:else if fileItems.length === 0}
        <div class="empty">{lang === "id" ? "File tidak ditemukan" : "No matching files"}</div>
      {:else}
        <div class="app-grid" bind:this={gridEl}>
          {#each fileItems as f, i (f.path)}
            <button
              type="button"
              class="app-card"
              class:selected={i === selectedIdx}
              onmouseenter={() => (selectedIdx = i)}
              onclick={() => openFileEntry(f)}
            >
              <span class="app-badge" style={f.is_dir ? "background:rgba(250,179,135,0.18);color:#fab387;" : "background:rgba(137,180,250,0.16);color:#89b4fa;"}>
                <Icon name={f.is_dir ? "shelf" : "notes"} size={13} color={f.is_dir ? "#fab387" : "#89b4fa"} />
              </span>
              <div class="app-meta">
                <div class="app-name">{f.name}</div>
                <div class="app-sub">{shortPath(f.path)}</div>
              </div>
              {#if i === selectedIdx}
                <span class="enter-tag">↵</span>
              {/if}
            </button>
          {/each}
        </div>
      {/if}
    {:else if unitResult !== null}
      <button type="button" class="instant-card calc" onclick={() => onCopyResult(unitResult.result)}>
        <div class="inst-left">
          <span class="inst-k">{unitResult.expr}</span>
          <span class="inst-v">{unitResult.result}</span>
        </div>
        <span class="inst-tag">↵ {lang === "id" ? "Salin" : "Copy"}</span>
      </button>
    {:else if calcResult !== null}
      <button type="button" class="instant-card calc" onclick={() => onCopyResult(calcResult)}>
        <div class="inst-left">
          <span class="inst-k">{query.trim()} =</span>
          <span class="inst-v">{calcResult}</span>
        </div>
        <span class="inst-tag">↵ {lang === "id" ? "Salin" : "Copy"}</span>
      </button>
    {:else if isActionMode}
      {#if filteredActions.length === 0}
        <div class="empty">{lang === "id" ? "Aksi tidak ditemukan" : "No matching action"}</div>
      {:else}
        <div class="app-grid" bind:this={gridEl}>
          {#each filteredActions as act, i (act.id)}
            <button
              type="button"
              class="app-card"
              class:selected={i === selectedIdx}
              onmouseenter={() => (selectedIdx = i)}
              onclick={() => onQuickAction(act.id)}
            >
              <span class="app-badge" style:background={`${act.color}22`} style:color={act.color}>
                <Icon name={act.icon} size={14} color={act.color} />
              </span>
              <div class="app-meta">
                <div class="app-name">{act.label}</div>
                <div class="app-sub mono">{act.cmd}</div>
              </div>
              {#if i === selectedIdx}
                <span class="enter-tag">↵</span>
              {/if}
            </button>
          {/each}
        </div>
      {/if}
    {:else if isSnippetMode}
      <div class="snip-head">
        <span class="snip-label">{lang === "id" ? "Snippets & Command Vault" : "Snippets & Command Vault"} ({filteredSnippets.length})</span>
        <button
          type="button"
          class="snip-add-btn"
          onclick={() => (addingSnippet = !addingSnippet)}
        >{addingSnippet ? (lang === "id" ? "Batal" : "Cancel") : (lang === "id" ? "+ Tambah" : "+ Add")}</button>
      </div>
      {#if addingSnippet}
        <form class="snip-form" onsubmit={addSnippet}>
          <div class="snip-row">
            <input
              type="text"
              placeholder={lang === "id" ? "Judul snippet..." : "Snippet title..."}
              bind:value={newSnipTitle}
              required
            />
            <input
              type="text"
              placeholder={lang === "id" ? "Tag (opsional)" : "Tags (optional)"}
              bind:value={newSnipTags}
            />
          </div>
          <div class="snip-row">
            <input
              type="text"
              class="mono"
              placeholder={lang === "id" ? "Command atau teks yang disimpan..." : "Command or text to save..."}
              bind:value={newSnipContent}
              required
            />
            <button type="submit" class="snip-save-btn">{lang === "id" ? "Simpan" : "Save"}</button>
          </div>
        </form>
      {/if}
      {#if filteredSnippets.length === 0}
        <div class="empty">{lang === "id" ? "Snippet tidak ditemukan" : "No matching snippets"}</div>
      {:else}
        <div class="app-grid" bind:this={gridEl}>
          {#each filteredSnippets as snip, i (snip.id)}
            <div
              class="app-card snip-card"
              class:selected={i === selectedIdx}
              role="button"
              tabindex="0"
              onmouseenter={() => (selectedIdx = i)}
              onclick={() => onCopyResult(snip.content)}
              onkeydown={(e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); onCopyResult(snip.content); } }}
            >
              <span class="app-badge snip-ico">;</span>
              <div class="app-meta">
                <div class="app-name">{snip.title}</div>
                <div class="app-sub mono">{snip.content}</div>
              </div>
              <button
                type="button"
                class="snip-del-btn"
                title={lang === "id" ? "Hapus snippet" : "Delete snippet"}
                aria-label="Delete snippet"
                onclick={(e) => { e.stopPropagation(); void removeSnippet(snip.id); }}
              >×</button>
            </div>
          {/each}
        </div>
      {/if}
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
    {:else if aiLoading || aiAnswer || aiError}
      <div class="ai-box">
        <div class="ai-head">
          <span class="ai-badge">✨ AI · {aiModel || "Gemini"}</span>
          <div class="ai-acts">
            {#if aiAnswer}
              <button type="button" class="snip-add-btn" onclick={() => onCopyResult(aiAnswer)}>
                ↵ {lang === "id" ? "Salin" : "Copy"}
              </button>
            {/if}
            {#if aiError}
              <button type="button" class="snip-add-btn" onclick={() => onQuickAction("settings")}>
                {lang === "id" ? "Buka Settings AI" : "Open AI Settings"}
              </button>
            {/if}
            <button type="button" class="ai-back" onclick={clearAiView}>
              {lang === "id" ? "Tutup" : "Clear"}
            </button>
          </div>
        </div>
        <div class="ai-q">{aiPromptShown}</div>
        {#if aiLoading}
          <div class="ai-body muted">{lang === "id" ? "AI sedang berpikir..." : "Thinking..."}</div>
        {:else if aiError}
          <div class="ai-body err">{aiError}</div>
        {:else}
          <div class="ai-body">{aiAnswer}</div>
        {/if}
      </div>
    {:else if isAiPrefix}
      <button type="button" class="instant-card ai-ask" onclick={() => aiPrefixPrompt && void runAskAi(aiPrefixPrompt)}>
        <div class="inst-left">
          <span class="inst-k">✨ {lang === "id" ? "Tanya AI" : "Ask AI"} ({aiModel || "Gemini"})</span>
          <span class="inst-v">{aiPrefixPrompt || (lang === "id" ? "Ketik pertanyaan Anda..." : "Type your question...")}</span>
        </div>
        <span class="inst-tag">↵ Ask</span>
      </button>
    {:else if webAction}
      <button type="button" class="instant-card web" onclick={() => onLaunchExec(webAction.label, `xdg-open '${webAction.url.replace(/'/g, "'\\''")}'`)}>
        <div class="inst-left">
          <span class="inst-k">{lang === "id" ? "Buka di Browser" : "Open in Browser"}</span>
          <span class="inst-v">{webAction.label}</span>
        </div>
        <span class="inst-tag">↵ Open</span>
      </button>
    {:else if hasFallbackChoices}
      <div class="fallback-hint">
        {lang === "id" ? "Aplikasi tidak ditemukan — pilih aksi cepat:" : "No matching app — choose a quick fallback:"}
      </div>
      <div class="app-grid" bind:this={gridEl}>
        <button
          type="button"
          class="app-card"
          class:selected={selectedIdx === 0}
          onmouseenter={() => (selectedIdx = 0)}
          onclick={() => {
            const q = query.trim();
            const url = `https://www.google.com/search?q=${encodeURIComponent(q)}`;
            onLaunchExec(`Google: ${q}`, `xdg-open '${url.replace(/'/g, "'\\''")}'`);
          }}
        >
          <span class="app-badge" style="background:rgba(137,180,250,0.2);color:#89b4fa;">G</span>
          <div class="app-meta">
            <div class="app-name">{lang === "id" ? "Cari di Google" : "Search Google"}</div>
            <div class="app-sub">"{query.trim()}"</div>
          </div>
          {#if selectedIdx === 0}<span class="enter-tag">↵</span>{/if}
        </button>
        {#if enableAi}
          <button
            type="button"
            class="app-card"
            class:selected={selectedIdx === 1}
            onmouseenter={() => (selectedIdx = 1)}
            onclick={() => void runAskAi(query.trim())}
          >
            <span class="app-badge" style="background:rgba(203,166,247,0.2);color:#cba6f7;">✨</span>
            <div class="app-meta">
              <div class="app-name">{lang === "id" ? "Tanya AI" : "Ask AI"} ({aiModel || "Gemini"})</div>
              <div class="app-sub">"{query.trim()}"</div>
            </div>
            {#if selectedIdx === 1}<span class="enter-tag">↵</span>{/if}
          </button>
        {/if}
      </div>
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
    background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(var(--accent-rgb, 137, 180, 250), 0.42);
    border-radius: 11px; padding: 7px 10px;
  }
  .search-in {
    flex: 1; min-width: 0; background: transparent; border: none; outline: none;
    color: #eae2d4; font: inherit; font-size: 12.5px; font-weight: 600;
  }
  .search-in::placeholder { color: #7a7368; }
  .mode-pills {
    display: inline-flex; gap: 2px; padding: 2px; border-radius: 7px; flex-shrink: 0;
    background: rgba(0, 0, 0, 0.34); border: 1px solid rgba(255, 255, 255, 0.08);
  }
  .mode-pills button {
    border: none; background: transparent; color: #9e9689; font: inherit; font-size: 9px; font-weight: 700;
    padding: 3px 6px; border-radius: 5px; cursor: pointer; transition: background 120ms, color 120ms;
  }
  .mode-pills button.active { background: rgba(var(--accent-rgb, 137, 180, 250), 0.22); color: var(--accent, #89b4fa); }
  .emoji-cats {
    display: flex; align-items: center; gap: 3px; margin-bottom: 6px;
    padding: 2px; border-radius: 8px; background: rgba(0, 0, 0, 0.28); border: 1px solid rgba(255, 255, 255, 0.08);
  }
  .ecat-btn {
    flex: 1; border: none; background: transparent; color: #9e9689; font: inherit; font-size: 11px; font-weight: 700;
    padding: 3px 0; border-radius: 6px; cursor: pointer; transition: background 110ms, color 110ms;
  }
  .ecat-btn:hover { background: rgba(255, 255, 255, 0.08); color: #eae2d4; }
  .ecat-btn.active { background: rgba(137, 180, 250, 0.22); color: #89b4fa; }
  .emoji-grid { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 5px; }
  .emoji-btn {
    height: 54px; border-radius: 9px; border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.05); cursor: pointer; padding: 4px 3px;
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px;
    transition: background 110ms, transform 110ms, border-color 110ms; min-width: 0;
  }
  .emoji-ch { font-size: 20px; line-height: 1.1; }
  .emoji-lbl {
    font-size: 8.5px; font-weight: 600; color: #9e9689; width: 100%; text-align: center;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .emoji-btn.selected {
    background: rgba(137, 180, 250, 0.2); border-color: rgba(137, 180, 250, 0.55); transform: scale(1.03);
  }
  .emoji-btn.selected .emoji-lbl { color: #eae2d4; }
  .tr-wrap { display: flex; flex-direction: column; gap: 7px; height: 100%; }
  .lang-search-row {
    display: flex; align-items: center; gap: 6px; padding: 5px 8px; border-radius: 8px;
    background: rgba(255, 255, 255, 0.07); border: 1px solid rgba(137, 180, 250, 0.3);
  }
  .lang-search-in {
    flex: 1; min-width: 0; background: transparent; border: none; outline: none;
    color: #eae2d4; font: inherit; font-size: 10.5px; font-weight: 600;
  }
  .lang-search-in::placeholder { color: #7a7368; }
  .tr-bar { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .tr-selects { display: inline-flex; align-items: center; gap: 5px; }
  .tr-sel {
    background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 7px; padding: 4px 8px; color: #eae2d4; font: inherit; font-size: 10px; font-weight: 700;
    outline: none; cursor: pointer; transition: background 120ms, border-color 120ms;
  }
  .tr-sel:hover, .tr-sel.active { background: rgba(137, 180, 250, 0.18); border-color: rgba(137, 180, 250, 0.45); color: #89b4fa; }
  .lang-grid {
    display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 5px;
  }
  .lang-chip {
    background: rgba(255, 255, 255, 0.06); border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 8px; padding: 6px 7px; color: #eae2d4; font: inherit; font-size: 10px; font-weight: 600;
    text-align: left; cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
    transition: background 110ms, border-color 110ms;
  }
  .lang-chip:hover { background: rgba(255, 255, 255, 0.14); }
  .lang-chip.selected { background: rgba(137, 180, 250, 0.2); border-color: rgba(137, 180, 250, 0.48); color: #89b4fa; font-weight: 700; }
  .tr-swap-btn {
    width: 24px; height: 24px; border-radius: 7px; border: 1px solid rgba(137, 180, 250, 0.32);
    background: rgba(137, 180, 250, 0.14); color: #89b4fa; font: inherit; font-size: 11px; font-weight: 700;
    cursor: pointer; display: inline-flex; align-items: center; justify-content: center;
  }
  .tr-swap-btn:hover { background: rgba(137, 180, 250, 0.25); }
  .tr-hint { font-size: 9px; color: #7a7368; font-weight: 600; }
  .tr-card {
    flex: 1; width: 100%; display: flex; align-items: flex-start; justify-content: space-between; gap: 12px;
    padding: 14px 16px; border-radius: 12px; text-align: left; font: inherit; cursor: pointer;
    background: rgba(166, 227, 161, 0.12); border: 1px solid rgba(166, 227, 161, 0.35); color: #ffffff;
  }
  .tr-card:hover { background: rgba(166, 227, 161, 0.18); }
  .tr-out { font-size: 15px; font-weight: 600; line-height: 1.45; white-space: pre-wrap; word-break: break-word; }
  .empty.err { color: #f38ba8; }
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
    background: rgba(var(--accent-rgb, 137, 180, 250), 0.16); border-color: rgba(var(--accent-rgb, 137, 180, 250), 0.48);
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
  .snip-head {
    display: flex; align-items: center; justify-content: space-between; margin-bottom: 6px; padding: 0 2px;
  }
  .snip-label { font-size: 9.5px; font-weight: 700; color: #9e9689; text-transform: uppercase; letter-spacing: 0.4px; }
  .snip-add-btn {
    border: 1px solid rgba(var(--accent-rgb, 137, 180, 250), 0.38); background: rgba(var(--accent-rgb, 137, 180, 250), 0.16);
    color: var(--accent, #89b4fa); border-radius: 6px; padding: 2px 8px; font: inherit; font-size: 9.5px; font-weight: 700; cursor: pointer;
  }
  .snip-form {
    display: flex; flex-direction: column; gap: 5px; margin-bottom: 7px; padding: 7px;
    border-radius: 9px; background: rgba(0, 0, 0, 0.28); border: 1px solid rgba(255, 255, 255, 0.1);
  }
  .snip-row { display: flex; gap: 5px; }
  .snip-row input {
    flex: 1; min-width: 0; background: rgba(255, 255, 255, 0.06); border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 6px; padding: 4px 7px; color: #eae2d4; font: inherit; font-size: 10px; outline: none;
  }
  .snip-row input:focus { border-color: var(--accent, #89b4fa); }
  .snip-row input.mono { font-family: monospace; }
  .snip-save-btn {
    border: none; border-radius: 6px; padding: 0 10px; background: rgba(166, 227, 161, 0.22);
    color: #a6e3a1; font: inherit; font-size: 10px; font-weight: 700; cursor: pointer;
  }
  .snip-ico { background: rgba(249, 226, 175, 0.16); color: #f9e2af; font-family: monospace; font-size: 14px; }
  .snip-del-btn {
    width: 18px; height: 18px; border-radius: 5px; border: none; background: transparent;
    color: #7a7368; font-size: 13px; line-height: 1; cursor: pointer; flex-shrink: 0;
  }
  .snip-del-btn:hover { background: rgba(243, 139, 168, 0.2); color: #f38ba8; }
  .fallback-hint { font-size: 9.5px; color: #9e9689; font-weight: 600; margin-bottom: 6px; padding: 0 2px; }
  .instant-card.ai-ask { background: rgba(203, 166, 247, 0.14); border-color: rgba(203, 166, 247, 0.4); }
  .ai-box {
    display: flex; flex-direction: column; gap: 6px; padding: 10px 12px; border-radius: 11px;
    background: rgba(203, 166, 247, 0.1); border: 1px solid rgba(203, 166, 247, 0.34);
  }
  .ai-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .ai-badge { font-size: 9.5px; font-weight: 700; color: #cba6f7; }
  .ai-acts { display: inline-flex; align-items: center; gap: 5px; }
  .ai-back {
    border: 1px solid rgba(255, 255, 255, 0.12); background: rgba(255, 255, 255, 0.06);
    color: #9e9689; border-radius: 6px; padding: 2px 7px; font: inherit; font-size: 9.5px; font-weight: 700; cursor: pointer;
  }
  .ai-back:hover { color: #eae2d4; background: rgba(255, 255, 255, 0.14); }
  .ai-q { font-size: 10px; color: #9e9689; font-style: italic; }
  .ai-body {
    font-size: 11.5px; color: #ffffff; line-height: 1.5; white-space: pre-wrap; word-break: break-word;
    user-select: text;
  }
  .ai-body.muted { color: #9e9689; }
  .ai-body.err { color: #f38ba8; }
</style>
