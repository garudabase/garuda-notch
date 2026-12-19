<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import {
    safeInvoke,
    type AiChatMessage,
    type AiConversation,
    type ClipItem,
    type DesktopApp,
    type FileEntry,
    type LauncherModeId,
    type PluginLauncherItem,
    type PluginManifest,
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
  let launcherPlugins = $state<PluginManifest[]>([]);
  let pluginItems = $state<PluginLauncherItem[]>([]);
  let pluginLoading = $state(false);
  let pluginTimer: ReturnType<typeof setTimeout> | undefined;
  let addingSnippet = $state(false);
  let newSnipTitle = $state("");
  let newSnipContent = $state("");
  let newSnipTags = $state("");
  let aiMessages = $state<AiChatMessage[]>([]);
  let aiHistory = $state<AiConversation[]>([]);
  let activeAiConvId = $state<string | null>(null);
  let aiFollowup = $state("");
  let aiLoading = $state(false);
  let aiError = $state("");
  let aiChatEl: HTMLDivElement | undefined = $state();
  let aiInputEl: HTMLInputElement | undefined = $state();

  function persistAiConversation(msgs: AiChatMessage[]) {
    if (msgs.length === 0) return;
    const convId = activeAiConvId ?? `ai-${Date.now()}`;
    activeAiConvId = convId;
    const firstUser = msgs.find((m) => m.role === "user")?.content ?? "AI Chat";
    const title = firstUser.length > 52 ? `${firstUser.slice(0, 52)}…` : firstUser;
    const updated_at = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
    const entry: AiConversation = { id: convId, title, updated_at, messages: msgs };
    const next = [entry, ...aiHistory.filter((c) => c.id !== convId)].slice(0, 20);
    aiHistory = next;
    void safeInvoke("save_ai_history", { items: next });
  }

  function openAiConversation(conv: AiConversation) {
    activeAiConvId = conv.id;
    aiMessages = conv.messages.map((m) => ({ ...m }));
    aiError = "";
    aiLoading = false;
    navActive = false;
    setTimeout(() => {
      if (aiChatEl) aiChatEl.scrollTop = aiChatEl.scrollHeight;
      aiInputEl?.focus();
    }, 25);
  }

  function deleteAiConversation(id: string) {
    const next = aiHistory.filter((c) => c.id !== id);
    aiHistory = next;
    void safeInvoke("save_ai_history", { items: next });
  }

  async function runAskAi(promptText: string) {
    const clean = promptText.trim();
    if (!clean || aiLoading) return;
    const prevHistory = aiMessages.map((m) => ({ role: m.role, content: m.content }));
    const withUser: AiChatMessage[] = [...aiMessages, { role: "user", content: clean }];
    aiMessages = withUser;
    aiFollowup = "";
    aiError = "";
    aiLoading = true;
    navActive = false;
    setTimeout(() => { if (aiChatEl) aiChatEl.scrollTop = aiChatEl.scrollHeight; }, 20);
    try {
      const res = await invoke<string>("ask_ai", { prompt: clean, history: prevHistory });
      const finalMsgs: AiChatMessage[] = [...withUser, { role: "assistant", content: res }];
      aiMessages = finalMsgs;
      persistAiConversation(finalMsgs);
    } catch (e) {
      aiError = String(e);
    } finally {
      aiLoading = false;
      setTimeout(() => {
        if (aiChatEl) aiChatEl.scrollTop = aiChatEl.scrollHeight;
        aiInputEl?.focus();
      }, 25);
    }
  }

  function clearAiView(showHistory = false) {
    activeAiConvId = null;
    aiMessages = [];
    aiFollowup = "";
    aiError = "";
    aiLoading = false;
    navActive = false;
    if (showHistory) query = "?";
    setTimeout(() => inputEl?.focus(), 15);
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
  let navActive = $state(false);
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
    navActive = false;
    activeAiConvId = null;
    aiMessages = [];
    aiFollowup = "";
    aiError = "";
    aiLoading = false;
    if (curMode === "clipboard") {
      void safeInvoke<ClipItem[]>("list_clipboard").then((res) => {
        if (res) clipItems = res;
        clipLoaded = true;
      });
    }
    setTimeout(() => inputEl?.focus(), 15);
  });

  const PINNED_CLIP_KEY = "garuda-notch-pinned-clips";
  function loadPinnedClips(): ClipItem[] {
    try {
      const raw = localStorage.getItem(PINNED_CLIP_KEY);
      const parsed = raw ? JSON.parse(raw) : [];
      return Array.isArray(parsed) ? parsed : [];
    } catch {
      return [];
    }
  }
  let pinnedClips = $state<ClipItem[]>(loadPinnedClips());

  function clipKey(item: ClipItem): string {
    return item.is_binary ? `bin:${item.id}` : `txt:${item.preview}`;
  }
  function isClipPinned(item: ClipItem): boolean {
    const k = clipKey(item);
    return pinnedClips.some((p) => clipKey(p) === k);
  }
  function togglePinClip(item: ClipItem) {
    const k = clipKey(item);
    const next = isClipPinned(item)
      ? pinnedClips.filter((p) => clipKey(p) !== k)
      : [item, ...pinnedClips].slice(0, 12);
    pinnedClips = next;
    try {
      localStorage.setItem(PINNED_CLIP_KEY, JSON.stringify(next));
    } catch {}
  }

  function detectClipMeta(item: ClipItem): { kind: "img" | "url" | "hex" | "json" | "text"; hex?: string } {
    if (item.is_binary) return { kind: "img" };
    const t = item.preview.trim();
    if (/^https?:\/\/\S+$/i.test(t)) return { kind: "url" };
    if (/^#([0-9a-f]{3}|[0-9a-f]{6}|[0-9a-f]{8})$/i.test(t)) return { kind: "hex", hex: t };
    if ((t.startsWith("{") && t.endsWith("}")) || (t.startsWith("[") && t.endsWith("]"))) {
      try {
        JSON.parse(t);
        return { kind: "json" };
      } catch {}
    }
    return { kind: "text" };
  }

  function formatClipJson(item: ClipItem) {
    try {
      const pretty = JSON.stringify(JSON.parse(item.preview.trim()), null, 2);
      onCopyResult(pretty);
    } catch {
      void pickClipItem(item);
    }
  }

  const filteredClips = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const seen = new Set<string>();
    const merged: ClipItem[] = [];
    for (const c of [...pinnedClips, ...clipItems]) {
      const k = clipKey(c);
      if (seen.has(k)) continue;
      seen.add(k);
      merged.push(c);
    }
    if (!q) return merged.slice(0, 16);
    return merged.filter((c) => c.preview.toLowerCase().includes(q)).slice(0, 16);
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
    navActive = false;
  });

  $effect(() => {
    if (!navActive) return;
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
  const filteredAiHistory = $derived.by(() => {
    if (!isAiPrefix) return [];
    const q = aiPrefixPrompt.toLowerCase();
    if (!q) return aiHistory;
    return aiHistory.filter(
      (c) =>
        c.title.toLowerCase().includes(q) ||
        c.messages.some((m) => m.content.toLowerCase().includes(q)),
    );
  });
  const matchedPlugin = $derived.by(() => {
    if (mode !== "apps") return null;
    const raw = query.trimStart();
    if (!raw) return null;
    const sorted = [...launcherPlugins].sort((a, b) => b.prefix.length - a.prefix.length);
    return sorted.find((p) => p.prefix && raw.startsWith(p.prefix)) ?? null;
  });
  const pluginQuery = $derived(
    matchedPlugin ? query.trimStart().slice(matchedPlugin.prefix.length).trim() : "",
  );

  $effect(() => {
    const plug = matchedPlugin;
    const q = pluginQuery;
    if (pluginTimer) clearTimeout(pluginTimer);
    if (!plug) {
      pluginItems = [];
      pluginLoading = false;
      return;
    }
    pluginLoading = true;
    pluginTimer = setTimeout(async () => {
      const res = await safeInvoke<PluginLauncherItem[]>("query_launcher_plugin", {
        id: plug.id,
        query: q,
      });
      if (matchedPlugin?.id === plug.id) {
        pluginItems = res ?? [];
        pluginLoading = false;
      }
    }, 120);
  });

  function runPluginItem(item: PluginLauncherItem) {
    if (item.url) {
      void safeInvoke("open_url_safe", { url: item.url });
      onClose();
    } else if (item.exec) {
      onLaunchExec(item.title, item.exec);
    } else if (item.copy) {
      onCopyResult(item.copy);
    }
  }

  const hasFallbackChoices = $derived(
    mode === "apps" &&
      query.trim().length > 0 &&
      !matchedPlugin &&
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

  function getGridCols(): number {
    return mode === "emoji" ? 6 : 2;
  }

  function getGridLen(): number {
    return mode === "emoji"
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
                : isAiPrefix
                  ? filteredAiHistory.length
                  : matchedPlugin
                    ? pluginItems.length
                    : hasFallbackChoices
                      ? (enableAi ? 2 : 1)
                      : filtered.length;
  }

  function executeSelected() {
    const idx = navActive ? selectedIdx : 0;
    if (mode === "translate") {
      if (trOut) onCopyResult(trOut);
      return;
    }
    if (mode === "emoji") {
      const chosen = filteredEmojis[idx];
      if (chosen) pickEmoji(chosen.e);
      return;
    }
    if (mode === "clipboard") {
      const chosen = filteredClips[idx];
      if (chosen) void pickClipItem(chosen);
      return;
    }
    if (mode === "files") {
      const chosen = fileItems[idx];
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
      const chosen = filteredActions[idx];
      if (chosen) onQuickAction(chosen.id);
      return;
    }
    if (isSnippetMode) {
      const chosen = filteredSnippets[idx];
      if (chosen) onCopyResult(chosen.content);
      return;
    }
    if (isShellMode) {
      const chosen = filteredBins[idx] || shellCmd;
      if (chosen) runInTerminal(chosen);
      return;
    }
    if (matchedPlugin) {
      const chosen = pluginItems[idx];
      if (chosen) runPluginItem(chosen);
      return;
    }
    if (webAction) {
      onLaunchExec(webAction.label, `xdg-open '${webAction.url.replace(/'/g, "'\\''")}'`);
      return;
    }
    if (isAiPrefix) {
      if (navActive && filteredAiHistory[idx]) {
        openAiConversation(filteredAiHistory[idx]);
      } else if (aiPrefixPrompt) {
        activeAiConvId = null;
        void runAskAi(aiPrefixPrompt);
      } else if (filteredAiHistory[0]) {
        openAiConversation(filteredAiHistory[0]);
      }
      return;
    }
    if (hasFallbackChoices) {
      const q = query.trim();
      if (!enableAi || idx === 0) {
        const url = `https://www.google.com/search?q=${encodeURIComponent(q)}`;
        onLaunchExec(`Google: ${q}`, `xdg-open '${url.replace(/'/g, "'\\''")}'`);
      } else {
        void runAskAi(q);
      }
      return;
    }
    const target = filtered[idx];
    if (target) void launch(target);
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
      executeSelected();
      return;
    }

    if (mode === "translate") {
      if (e.key === "Tab") {
        e.preventDefault();
        swapTrLangs();
      }
      return;
    }

    const len = getGridLen();
    if (len === 0) return;

    const atEnd = (inputEl?.selectionStart ?? 0) === query.length && (inputEl?.selectionEnd ?? 0) === query.length;
    if (e.key === "ArrowDown" || (e.key === "Tab" && !e.shiftKey) || (e.key === "ArrowRight" && atEnd)) {
      e.preventDefault();
      navActive = true;
      selectedIdx = 0;
      inputEl?.blur();
    }
  }

  function handleWindowNavKey(e: KeyboardEvent) {
    if (!navActive) return;
    if (addingSnippet || trPick || aiMessages.length > 0 || aiLoading) return;
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      onClose();
      return;
    }
    if (e.key === "Enter") {
      e.preventDefault();
      executeSelected();
      return;
    }
    const cols = getGridCols();
    const len = getGridLen();
    if (len === 0) {
      navActive = false;
      inputEl?.focus();
      return;
    }
    if (e.key === "ArrowRight" || (e.key === "Tab" && !e.shiftKey)) {
      e.preventDefault();
      selectedIdx = (selectedIdx + 1) % len;
    } else if (e.key === "ArrowLeft" || (e.key === "Tab" && e.shiftKey)) {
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
        navActive = false;
        inputEl?.focus();
      }
    } else if (e.key === "Backspace" || (e.key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey)) {
      navActive = false;
      inputEl?.focus();
    }
  }

  onMount(() => {
    setTimeout(() => inputEl?.focus(), 20);
    window.addEventListener("keydown", handleWindowNavKey);
    void safeInvoke<DesktopApp[]>("list_desktop_apps").then((res) => {
      if (res && res.length > 0) apps = res;
    });
    void safeInvoke<string[]>("list_path_bins").then((res) => {
      if (res && res.length > 0) pathBins = res;
    });
    void safeInvoke<SnippetItem[]>("list_snippets").then((res) => {
      if (res) snippets = res;
    });
    void safeInvoke<AiConversation[]>("list_ai_history").then((res) => {
      if (res) aiHistory = res;
    });
    void safeInvoke<PluginManifest[]>("list_plugins").then((res) => {
      if (res) {
        launcherPlugins = res.filter(
          (p) => p.enabled && (p.type === "launcher" || p.type === "both") && p.prefix.trim().length > 0,
        );
      }
    });
    return () => {
      window.removeEventListener("keydown", handleWindowNavKey);
    };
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
      onfocus={() => (navActive = false)}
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
              style:--i={i}
              class:selected={navActive && i === selectedIdx}
              title={item.k}
              onmouseenter={() => { selectedIdx = i; navActive = true; }}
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
          {#each filteredClips as item, i (clipKey(item))}
            {@const meta = detectClipMeta(item)}
            {@const pinned = isClipPinned(item)}
            <div
              class="app-card clip-card"
              class:selected={navActive && i === selectedIdx}
              class:pinned
              role="button"
              tabindex="0"
              onmouseenter={() => { selectedIdx = i; navActive = true; }}
              onclick={() => void pickClipItem(item)}
              onkeydown={(e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); void pickClipItem(item); } }}
            >
              {#if item.is_binary && item.thumb}
                <img class="app-icon" src={item.thumb} alt="" />
              {:else if meta.kind === "hex" && meta.hex}
                <span class="clip-swatch" style:background={meta.hex}></span>
              {:else}
                <span class="app-badge" style={meta.kind === "url" ? "background:rgba(137,180,250,0.18);color:#89b4fa;" : meta.kind === "json" ? "background:rgba(166,227,161,0.18);color:#a6e3a1;" : "background:rgba(203,166,247,0.18);color:#cba6f7;"}>
                  <Icon name={item.is_binary ? "shot" : meta.kind === "url" ? "globe" : "clip"} size={13} color={meta.kind === "url" ? "#89b4fa" : meta.kind === "json" ? "#a6e3a1" : "#cba6f7"} />
                </span>
              {/if}
              <div class="app-meta">
                <div class="app-name">{item.preview}</div>
                <div class="app-sub">
                  {#if pinned}<span class="pin-tag">★</span>{/if}
                  {meta.kind === "img" ? "Image" : meta.kind === "url" ? "URL" : meta.kind === "hex" ? "HEX Color" : meta.kind === "json" ? "JSON" : "Text"}
                </div>
              </div>
              <div class="clip-acts">
                {#if meta.kind === "url"}
                  <button
                    type="button"
                    class="clip-qa"
                    title={lang === "id" ? "Buka URL" : "Open URL"}
                    onclick={(e) => {
                      e.stopPropagation();
                      const u = item.preview.trim();
                      onLaunchExec(u, `xdg-open '${u.replace(/'/g, "'\\''")}'`);
                    }}
                  >↗</button>
                {:else if meta.kind === "json"}
                  <button
                    type="button"
                    class="clip-qa json"
                    title={lang === "id" ? "Format & Salin JSON" : "Pretty & Copy JSON"}
                    onclick={(e) => { e.stopPropagation(); formatClipJson(item); }}
                  >&#123;&#125;</button>
                {/if}
                <button
                  type="button"
                  class="clip-pin-btn"
                  class:on={pinned}
                  title={pinned ? (lang === "id" ? "Lepas pin" : "Unpin") : (lang === "id" ? "Sematkan (Pin)" : "Pin")}
                  aria-label="Pin clipboard item"
                  onclick={(e) => { e.stopPropagation(); togglePinClip(item); }}
                >★</button>
              </div>
            </div>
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
              class:selected={navActive && i === selectedIdx}
              onmouseenter={() => { selectedIdx = i; navActive = true; }}
              onclick={() => openFileEntry(f)}
            >
              <span class="app-badge" style={f.is_dir ? "background:rgba(250,179,135,0.18);color:#fab387;" : "background:rgba(137,180,250,0.16);color:#89b4fa;"}>
                <Icon name={f.is_dir ? "shelf" : "notes"} size={13} color={f.is_dir ? "#fab387" : "#89b4fa"} />
              </span>
              <div class="app-meta">
                <div class="app-name">{f.name}</div>
                <div class="app-sub">{shortPath(f.path)}</div>
              </div>
              {#if navActive && i === selectedIdx}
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
              class:selected={navActive && i === selectedIdx}
              onmouseenter={() => { selectedIdx = i; navActive = true; }}
              onclick={() => onQuickAction(act.id)}
            >
              <span class="app-badge" style:background={`${act.color}22`} style:color={act.color}>
                <Icon name={act.icon} size={14} color={act.color} />
              </span>
              <div class="app-meta">
                <div class="app-name">{act.label}</div>
                <div class="app-sub mono">{act.cmd}</div>
              </div>
              {#if navActive && i === selectedIdx}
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
              class:selected={navActive && i === selectedIdx}
              role="button"
              tabindex="0"
              onmouseenter={() => { selectedIdx = i; navActive = true; }}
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
              class:selected={navActive && i === selectedIdx}
              onmouseenter={() => { selectedIdx = i; navActive = true; }}
              onclick={() => runInTerminal(bin)}
            >
              <span class="app-badge bin-ico">&gt;_</span>
              <div class="app-meta">
                <div class="app-name mono">{bin}</div>
                <div class="app-sub">{lang === "id" ? "Jalankan di Terminal" : "Run in Terminal"}</div>
              </div>
              {#if navActive && i === selectedIdx}
                <span class="enter-tag">↵</span>
              {/if}
            </button>
          {/each}
        </div>
      {/if}
    {:else if aiLoading || aiMessages.length > 0 || aiError}
      <div class="ai-box">
        <div class="ai-head">
          <span class="ai-badge">✨ AI · {aiModel || "Gemini"}</span>
          <div class="ai-acts">
            {#if aiError}
              <button type="button" class="snip-add-btn" onclick={() => onQuickAction("settings")}>
                {lang === "id" ? "Settings AI" : "AI Settings"}
              </button>
            {/if}
            <button type="button" class="ai-back" onclick={() => clearAiView(true)}>
              {lang === "id" ? "Riwayat" : "History"}
            </button>
            <button type="button" class="ai-back" onclick={() => clearAiView(false)}>
              {lang === "id" ? "Chat Baru" : "New Chat"}
            </button>
          </div>
        </div>
        <div class="ai-chat" bind:this={aiChatEl}>
          {#each aiMessages as msg, idx (idx)}
            <div class="ai-msg" class:user={msg.role === "user"} class:bot={msg.role === "assistant"}>
              <div class="ai-body">{msg.content}</div>
              {#if msg.role === "assistant"}
                <button type="button" class="ai-copy-mini" onclick={() => onCopyResult(msg.content)}>
                  {lang === "id" ? "Salin" : "Copy"}
                </button>
              {/if}
            </div>
          {/each}
          {#if aiLoading}
            <div class="ai-msg bot"><div class="ai-body muted">{lang === "id" ? "AI sedang berpikir..." : "Thinking..."}</div></div>
          {/if}
          {#if aiError}
            <div class="ai-msg bot"><div class="ai-body err">{aiError}</div></div>
          {/if}
        </div>
        <form
          class="ai-follow-row"
          onsubmit={(e) => {
            e.preventDefault();
            if (aiFollowup.trim()) void runAskAi(aiFollowup);
          }}
        >
          <input
            bind:this={aiInputEl}
            type="text"
            class="ai-follow-in"
            placeholder={lang === "id" ? "Tanya lanjutan... (Enter kirim)" : "Ask a follow-up... (Enter to send)"}
            bind:value={aiFollowup}
            disabled={aiLoading}
            onkeydown={(e) => {
              if (e.key === "Escape") {
                e.preventDefault();
                e.stopPropagation();
                onClose();
              }
            }}
          />
          <button type="submit" class="snip-add-btn" disabled={aiLoading || !aiFollowup.trim()}>
            {lang === "id" ? "Kirim" : "Send"}
          </button>
        </form>
      </div>
    {:else if isAiPrefix}
      {#if aiPrefixPrompt}
        <button
          type="button"
          class="instant-card ai-ask"
          style="margin-bottom:7px;"
          onclick={() => { activeAiConvId = null; void runAskAi(aiPrefixPrompt); }}
        >
          <div class="inst-left">
            <span class="inst-k">✨ {lang === "id" ? "Tanya AI Baru" : "Ask AI"} ({aiModel || "Gemini"})</span>
            <span class="inst-v">{aiPrefixPrompt}</span>
          </div>
          <span class="inst-tag">↵ Ask</span>
        </button>
      {/if}
      {#if filteredAiHistory.length > 0}
        <div class="snip-head">
          <span class="snip-label">{lang === "id" ? "Riwayat Chat AI" : "AI Chat History"} ({filteredAiHistory.length})</span>
        </div>
        <div class="app-grid" bind:this={gridEl}>
          {#each filteredAiHistory as conv, i (conv.id)}
            <div
              class="app-card snip-card"
              class:selected={navActive && i === selectedIdx}
              role="button"
              tabindex="0"
              onmouseenter={() => { selectedIdx = i; navActive = true; }}
              onclick={() => openAiConversation(conv)}
              onkeydown={(e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); openAiConversation(conv); } }}
            >
              <span class="app-badge" style="background:rgba(203,166,247,0.18);color:#cba6f7;">✨</span>
              <div class="app-meta">
                <div class="app-name">{conv.title}</div>
                <div class="app-sub">{conv.messages.length} {lang === "id" ? "pesan" : "msgs"} · {conv.updated_at}</div>
              </div>
              <button
                type="button"
                class="snip-del-btn"
                title={lang === "id" ? "Hapus riwayat" : "Delete chat"}
                aria-label="Delete chat"
                onclick={(e) => { e.stopPropagation(); deleteAiConversation(conv.id); }}
              >×</button>
            </div>
          {/each}
        </div>
      {:else if !aiPrefixPrompt}
        <button type="button" class="instant-card ai-ask" onclick={() => inputEl?.focus()}>
          <div class="inst-left">
            <span class="inst-k">✨ {lang === "id" ? "Tanya AI" : "Ask AI"} ({aiModel || "Gemini"})</span>
            <span class="inst-v">{lang === "id" ? "Ketik pertanyaan Anda..." : "Type your question..."}</span>
          </div>
          <span class="inst-tag">↵ Ask</span>
        </button>
      {/if}
    {:else if matchedPlugin}
      <div class="snip-head">
        <span class="snip-label">{matchedPlugin.name} ({matchedPlugin.prefix})</span>
      </div>
      {#if pluginLoading}
        <div class="empty">{lang === "id" ? "Menjalankan plugin..." : "Running plugin..."}</div>
      {:else if pluginItems.length === 0}
        <div class="empty">{lang === "id" ? "Tidak ada hasil plugin" : "No plugin results"}</div>
      {:else}
        <div class="app-grid" bind:this={gridEl}>
          {#each pluginItems as item, i (`${item.title}-${i}`)}
            <button
              type="button"
              class="app-card"
              class:selected={navActive && i === selectedIdx}
              onmouseenter={() => { selectedIdx = i; navActive = true; }}
              onclick={() => runPluginItem(item)}
            >
              <span
                class="app-badge"
                style:background={`${item.color || "#89b4fa"}22`}
                style:color={item.color || "#89b4fa"}
              >{item.badge || "⚡"}</span>
              <div class="app-meta">
                <div class="app-name">{item.title}</div>
                {#if item.subtitle}
                  <div class="app-sub">{item.subtitle}</div>
                {/if}
              </div>
              {#if navActive && i === selectedIdx}<span class="enter-tag">↵</span>{/if}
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
    {:else if hasFallbackChoices}
      <div class="fallback-hint">
        {lang === "id" ? "Aplikasi tidak ditemukan — pilih aksi cepat:" : "No matching app — choose a quick fallback:"}
      </div>
      <div class="app-grid" bind:this={gridEl}>
        <button
          type="button"
          class="app-card"
          class:selected={navActive && selectedIdx === 0}
          onmouseenter={() => { selectedIdx = 0; navActive = true; }}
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
          {#if navActive && selectedIdx === 0}<span class="enter-tag">↵</span>{/if}
        </button>
        {#if enableAi}
          <button
            type="button"
            class="app-card"
            class:selected={navActive && selectedIdx === 1}
            onmouseenter={() => { selectedIdx = 1; navActive = true; }}
            onclick={() => void runAskAi(query.trim())}
          >
            <span class="app-badge" style="background:rgba(203,166,247,0.2);color:#cba6f7;">✨</span>
            <div class="app-meta">
              <div class="app-name">{lang === "id" ? "Tanya AI" : "Ask AI"} ({aiModel || "Gemini"})</div>
              <div class="app-sub">"{query.trim()}"</div>
            </div>
            {#if navActive && selectedIdx === 1}<span class="enter-tag">↵</span>{/if}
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
            style:--i={i}
            class:selected={navActive && i === selectedIdx}
            onmouseenter={() => { selectedIdx = i; navActive = true; }}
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
            {#if navActive && i === selectedIdx}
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
    animation: fadeIn 260ms cubic-bezier(0.32, 1.22, 0.6, 1);
  }
  @keyframes fadeIn {
    from { opacity: 0; filter: blur(6px); transform: translateY(-6px) scale(0.95); }
    to { opacity: 1; filter: blur(0); transform: translateY(0) scale(1); }
  }
  @keyframes cardPop {
    from { opacity: 0; transform: translateY(5px) scale(0.95); }
    to { opacity: 1; transform: translateY(0) scale(1); }
  }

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
    padding: 3px 6px; border-radius: 5px; cursor: pointer;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), background 120ms, color 120ms;
  }
  .mode-pills button:active { transform: scale(0.92); }
  .mode-pills button.active { background: rgba(var(--accent-rgb, 137, 180, 250), 0.22); color: var(--accent, #89b4fa); }
  .emoji-cats {
    display: flex; align-items: center; gap: 3px; margin-bottom: 6px;
    padding: 2px; border-radius: 8px; background: rgba(0, 0, 0, 0.28); border: 1px solid rgba(255, 255, 255, 0.08);
  }
  .ecat-btn {
    flex: 1; border: none; background: transparent; color: #9e9689; font: inherit; font-size: 11px; font-weight: 700;
    padding: 3px 0; border-radius: 6px; cursor: pointer;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), background 110ms, color 110ms;
  }
  .ecat-btn:hover { background: rgba(255, 255, 255, 0.08); color: #eae2d4; }
  .ecat-btn:active { transform: scale(0.9); }
  .ecat-btn.active { background: rgba(var(--accent-rgb, 137, 180, 250), 0.22); color: var(--accent, #89b4fa); }
  .emoji-grid { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 5px; }
  .emoji-btn {
    height: 54px; border-radius: 9px; border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.05); cursor: pointer; padding: 4px 3px;
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px;
    transition: background 120ms, transform 170ms cubic-bezier(0.34, 1.56, 0.64, 1), border-color 120ms; min-width: 0;
    animation: cardPop 200ms cubic-bezier(0.32, 1.2, 0.6, 1) backwards;
    animation-delay: calc(min(var(--i, 0), 17) * 10ms);
  }
  .emoji-ch { font-size: 20px; line-height: 1.1; }
  .emoji-lbl {
    font-size: 8.5px; font-weight: 600; color: #9e9689; width: 100%; text-align: center;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .emoji-btn.selected {
    background: rgba(var(--accent-rgb, 137, 180, 250), 0.2); border-color: rgba(var(--accent-rgb, 137, 180, 250), 0.55); transform: scale(1.04);
  }
  .emoji-btn:active { transform: scale(0.92); }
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
    border-radius: 10px; color: #eae2d4; font: inherit; cursor: pointer; min-width: 0;
    transition: transform 170ms cubic-bezier(0.34, 1.56, 0.64, 1), background 120ms, border-color 120ms;
    animation: cardPop 210ms cubic-bezier(0.32, 1.2, 0.6, 1) backwards;
    animation-delay: calc(min(var(--i, 0), 11) * 16ms);
  }
  .app-card:active { transform: scale(0.96); }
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
    display: flex; flex-direction: column; gap: 6px; padding: 8px 10px; border-radius: 11px; height: 100%; box-sizing: border-box;
    background: rgba(203, 166, 247, 0.08); border: 1px solid rgba(203, 166, 247, 0.3);
  }
  .ai-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; flex-shrink: 0; }
  .ai-badge { font-size: 9.5px; font-weight: 700; color: #cba6f7; }
  .ai-acts { display: inline-flex; align-items: center; gap: 5px; }
  .ai-back {
    border: 1px solid rgba(255, 255, 255, 0.12); background: rgba(255, 255, 255, 0.06);
    color: #9e9689; border-radius: 6px; padding: 2px 7px; font: inherit; font-size: 9.5px; font-weight: 700; cursor: pointer;
  }
  .ai-back:hover { color: #eae2d4; background: rgba(255, 255, 255, 0.14); }
  .ai-chat {
    flex: 1; min-height: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 6px; padding-right: 2px;
    scrollbar-width: thin; scrollbar-color: rgba(255, 255, 255, 0.16) transparent;
  }
  .ai-msg {
    display: flex; flex-direction: column; gap: 4px; padding: 6px 9px; border-radius: 9px; max-width: 92%;
  }
  .ai-msg.user {
    align-self: flex-end; background: rgba(var(--accent-rgb, 137, 180, 250), 0.18);
    border: 1px solid rgba(var(--accent-rgb, 137, 180, 250), 0.32);
  }
  .ai-msg.bot {
    align-self: flex-start; background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.09);
  }
  .ai-copy-mini {
    align-self: flex-end; border: none; background: rgba(166, 227, 161, 0.16); color: #a6e3a1;
    border-radius: 5px; padding: 1px 6px; font: inherit; font-size: 8.5px; font-weight: 700; cursor: pointer;
  }
  .ai-copy-mini:hover { background: rgba(166, 227, 161, 0.28); }
  .ai-follow-row { display: flex; gap: 5px; flex-shrink: 0; }
  .ai-follow-in {
    flex: 1; min-width: 0; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 7px; padding: 5px 8px; color: #eae2d4; font: inherit; font-size: 10.5px; outline: none;
  }
  .ai-follow-in:focus { border-color: #cba6f7; }
  .ai-body {
    font-size: 11px; color: #ffffff; line-height: 1.45; white-space: pre-wrap; word-break: break-word;
    user-select: text;
  }
  .ai-body.muted { color: #9e9689; }
  .ai-body.err { color: #f38ba8; }
  .clip-card.pinned { border-color: rgba(249, 226, 175, 0.34); background: rgba(249, 226, 175, 0.06); }
  .clip-swatch {
    width: 28px; height: 28px; border-radius: 8px; flex-shrink: 0;
    border: 1.5px solid rgba(255, 255, 255, 0.32); box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.25);
  }
  .pin-tag { color: #f9e2af; margin-right: 3px; }
  .clip-acts { display: inline-flex; align-items: center; gap: 3px; flex-shrink: 0; }
  .clip-qa {
    height: 20px; min-width: 20px; padding: 0 5px; border-radius: 6px; border: none;
    background: rgba(137, 180, 250, 0.18); color: #89b4fa; font: inherit; font-size: 9px; font-weight: 700;
    cursor: pointer; transition: transform 140ms cubic-bezier(0.34, 1.56, 0.64, 1), background 120ms;
  }
  .clip-qa.json { background: rgba(166, 227, 161, 0.18); color: #a6e3a1; font-family: monospace; }
  .clip-qa:hover { transform: scale(1.08); filter: brightness(1.15); }
  .clip-pin-btn {
    width: 20px; height: 20px; border-radius: 6px; border: none; background: transparent;
    color: #5c564d; font-size: 11px; cursor: pointer; display: inline-flex; align-items: center; justify-content: center;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), color 120ms, background 120ms;
  }
  .clip-pin-btn:hover { color: #f9e2af; background: rgba(249, 226, 175, 0.14); transform: scale(1.12); }
  .clip-pin-btn.on { color: #f9e2af; }
</style>
