<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import {
    DEFAULT_ACTION_ITEMS,
    DEFAULT_LAUNCHER_MODES,
    DEFAULT_LEFT_TABS,
    DEFAULT_PILL_ITEMS,
    DEFAULT_RIGHT_TABS,
    normalizeActionItems,
    normalizeLauncherModes,
    normalizeLeftTabs,
    normalizePillItems,
    normalizeRightTabs,
    safeInvoke,
    type ActionItemId,
    type LauncherModeId,
    type LeftTabId,
    type PillItemConfig,
    type PillItemId,
    type PillMode,
    type PluginManifest,
    type RightTabId,
    type SystemThemePalette,
    type TabItemConfig,
    type UserSettings,
  } from "../ipc";
  import { listen } from "@tauri-apps/api/event";
  import { ICON_PATHS, type IconName } from "../icons/paths";
  import { t, type I18nKey } from "../i18n";
  import Icon from "./Icon.svelte";
  import GarudaLogo from "./GarudaLogo.svelte";
  import PluginsSettingsTab from "./PluginsSettingsTab.svelte";
  import Slider from "./Slider.svelte";

  interface Props {
    settings: UserSettings;
    standalone?: boolean;
    onUpdate: (next: UserSettings) => void;
    onClose: () => void;
  }

  let { settings, standalone = false, onUpdate, onClose }: Props = $props();

  type TabId = "appearance" | "notch" | "launcher" | "plugins" | "ai" | "behavior" | "notifications" | "system" | "about";
  const TABS: { id: TabId; labelKey: I18nKey; icon: IconName }[] = [
    { id: "appearance", labelKey: "settings.tab.appearance", icon: "palette" },
    { id: "notch", labelKey: "settings.tab.notch", icon: "sliders" },
    { id: "launcher", labelKey: "settings.tab.launcher", icon: "search" },
    { id: "plugins", labelKey: "settings.tab.plugins", icon: "plugin" },
    { id: "ai", labelKey: "settings.tab.ai", icon: "cloud" },
    { id: "behavior", labelKey: "settings.tab.behavior", icon: "actions" },
    { id: "notifications", labelKey: "settings.tab.notifications", icon: "bell" },
    { id: "system", labelKey: "settings.tab.system", icon: "cpu" },
    { id: "about", labelKey: "settings.tab.about", icon: "privacy" },
  ];
  const tr = (key: I18nKey) => t(settings.language, key);

  const PILL_META: Record<string, { label: string; icon?: IconName; color: string; hasAuto: boolean; hint: string }> = {
    garuda: { label: "GarudaBase Logo", color: "#f59e0b", hasAuto: false, hint: "Brand icon" },
    clock: { label: "Clock", icon: "timer", color: "#eae2d4", hasAuto: false, hint: "Current time" },
    cpu: { label: "CPU", icon: "cpu", color: "#89b4fa", hasAuto: true, hint: "Auto: ≥ 80% load" },
    ram: { label: "RAM", icon: "ram", color: "#cba6f7", hasAuto: true, hint: "Auto: ≥ 80% used" },
    disk: { label: "Storage", icon: "storage", color: "#fab387", hasAuto: true, hint: "Auto: ≥ 85% full" },
    battery: { label: "Battery", icon: "battery", color: "#a6e3a1", hasAuto: true, hint: "Auto: low / charging" },
    privacy: { label: "Privacy", icon: "privacy", color: "#f38ba8", hasAuto: true, hint: "Cam, Mic, Share, Scratchpad" },
    media: { label: "Media", icon: "media", color: "#fab387", hasAuto: true, hint: "Auto: saat play" },
    timer: { label: "Timer / Pomo", icon: "timer", color: "#89b4fa", hasAuto: true, hint: "Auto: saat aktif" },
    dnd: { label: "Do Not Disturb", icon: "moon", color: "#cba6f7", hasAuto: true, hint: "Auto: saat DND on" },
    caffeine: { label: "Caffeine", icon: "caffeine", color: "#f9e2af", hasAuto: true, hint: "Auto: saat aktif" },
    notif: { label: "Notifications", icon: "bell", color: "#f9e2af", hasAuto: true, hint: "Auto: saat ada notif" },
  };

  let installedPlugins = $state<PluginManifest[]>([]);
  let notchSub = $state<"pill" | "left" | "right" | "actions">("pill");
  let dragIdx = $state<number | null>(null);
  let overIdx = $state<number | null>(null);

  const LEFT_TAB_META: Record<string, { label: string; icon: IconName; color: string }> = {
    calendar: { label: "Calendar", icon: "calendar", color: "#89b4fa" },
    agenda: { label: "Agenda", icon: "agenda", color: "#cba6f7" },
    notes: { label: "Notes", icon: "notes", color: "#a6e3a1" },
    weather: { label: "Weather", icon: "cloud", color: "#f9e2af" },
  };

  const RIGHT_TAB_META: Record<string, { label: string; icon: IconName; color: string }> = {
    system: { label: "System & Media", icon: "system", color: "#89b4fa" },
    notif: { label: "Notifications", icon: "bell", color: "#f9e2af" },
    actions: { label: "Action Center", icon: "actions", color: "#cba6f7" },
    privacy: { label: "Privacy", icon: "privacy", color: "#f38ba8" },
    shelf: { label: "Drop Shelf", icon: "shelf", color: "#fab387" },
    tools: { label: "Tools", icon: "tools", color: "#94e2d5" },
  };

  const ACTION_ITEM_META: Record<string, { label: string; icon: IconName; color: string }> = {
    power: { label: "Power Profile", icon: "cpu", color: "#89b4fa" },
    caffeine: { label: "Caffeine", icon: "caffeine", color: "#cba6f7" },
    theme: { label: "Dark / Light Mode", icon: "moon", color: "#f9e2af" },
    shot: { label: "Screenshot", icon: "shot", color: "#94e2d5" },
    clip: { label: "Clipboard", icon: "clip", color: "#74c7ec" },
    mixer: { label: "Audio & Mixer", icon: "sliders", color: "#cba6f7" },
    dnd: { label: "Do Not Disturb", icon: "bell", color: "#f38ba8" },
    prefs: { label: "Settings", icon: "settings", color: "#a6e3a1" },
  };

  function getActionItemMeta(id: string) {
    if (ACTION_ITEM_META[id]) return ACTION_ITEM_META[id];
    const p = findPlugin(id);
    return {
      label: p ? `${p.tab_label || p.name} (Plugin)` : id.replace(/^plugin:/, ""),
      icon: safeIcon(p?.icon, "plugin"),
      color: "#94e2d5",
    };
  }

  function safeIcon(name?: string, fallback: IconName = "plugin"): IconName {
    if (name && Object.prototype.hasOwnProperty.call(ICON_PATHS, name)) return name as IconName;
    return fallback;
  }

  function findPlugin(id: string): PluginManifest | undefined {
    if (!id.startsWith("plugin:")) return undefined;
    const rawId = id.slice(7);
    return installedPlugins.find((p) => p.id === rawId);
  }

  function getPillMeta(id: string) {
    if (PILL_META[id]) return PILL_META[id];
    const p = findPlugin(id);
    return {
      label: p ? `${p.name} (Plugin)` : id.replace(/^plugin:/, ""),
      icon: safeIcon(p?.icon, "plugin"),
      color: "#94e2d5",
      hasAuto: false,
      hint: p?.description || "Plugin widget",
    };
  }

  function getLeftTabMeta(id: string) {
    if (LEFT_TAB_META[id]) return LEFT_TAB_META[id];
    const p = findPlugin(id);
    return {
      label: p ? `${p.tab_label || p.name} (Plugin)` : id.replace(/^plugin:/, ""),
      icon: safeIcon(p?.icon, "plugin"),
      color: "#94e2d5",
    };
  }

  function getRightTabMeta(id: string) {
    if (RIGHT_TAB_META[id]) return RIGHT_TAB_META[id];
    const p = findPlugin(id);
    return {
      label: p ? `${p.tab_label || p.name} (Plugin)` : id.replace(/^plugin:/, ""),
      icon: safeIcon(p?.icon, "plugin"),
      color: "#94e2d5",
    };
  }

  const LAUNCHER_MODE_META: Record<LauncherModeId, { label: string; icon: IconName; color: string; hint: string }> = {
    apps: { label: "Apps", icon: "search", color: "#89b4fa", hint: "Desktop apps, calc, !actions, > cmd" },
    emoji: { label: "Emoji", icon: "palette", color: "#f9e2af", hint: "340+ categorized emojis & flags" },
    translate: { label: "Translate", icon: "cloud", color: "#94e2d5", hint: "Google Translate (100+ languages)" },
    clipboard: { label: "Clipboard", icon: "clip", color: "#cba6f7", hint: "Search & paste cliphist history" },
    files: { label: "Files", icon: "shelf", color: "#fab387", hint: "Quick search Projects/Downloads/Docs" },
  };

  const pillItems = $derived(normalizePillItems(settings.pill_items, installedPlugins));
  const leftTabs = $derived(normalizeLeftTabs(settings.left_tabs, installedPlugins));
  const rightTabs = $derived(normalizeRightTabs(settings.right_tabs, installedPlugins));
  const actionItems = $derived(normalizeActionItems(settings.action_items, installedPlugins));
  const launcherModes = $derived(normalizeLauncherModes(settings.launcher_modes));

  function toggleLauncherMode(id: LauncherModeId) {
    const visibleCount = launcherModes.filter((m) => m.visible).length;
    const target = launcherModes.find((m) => m.id === id);
    if (target?.visible && visibleCount <= 1) return;
    patch({ launcher_modes: launcherModes.map((m) => (m.id === id ? { ...m, visible: !m.visible } : m)) });
  }

  function reorderLauncherModes(from: number, to: number) {
    if (from === to || from < 0 || to < 0 || from >= launcherModes.length || to >= launcherModes.length) return;
    const next = [...launcherModes];
    const [moved] = next.splice(from, 1);
    next.splice(to, 0, moved);
    patch({ launcher_modes: next });
  }

  function setPillMode(id: PillItemId, mode: PillMode) {
    patch({ pill_items: pillItems.map((it) => (it.id === id ? { ...it, mode } : it)) });
  }

  function reorderPill(from: number, to: number) {
    if (from === to || from < 0 || to < 0 || from >= pillItems.length || to >= pillItems.length) return;
    const next = [...pillItems];
    const [moved] = next.splice(from, 1);
    next.splice(to, 0, moved);
    patch({ pill_items: next });
  }

  function resetPillItems() {
    patch({ pill_items: DEFAULT_PILL_ITEMS.map((i) => ({ ...i })) });
  }

  function toggleLeftTab(id: LeftTabId) {
    const visibleCount = leftTabs.filter((t) => t.visible).length;
    const target = leftTabs.find((t) => t.id === id);
    if (target?.visible && visibleCount <= 1) return;
    patch({ left_tabs: leftTabs.map((t) => (t.id === id ? { ...t, visible: !t.visible } : t)) });
  }

  function reorderLeftTabs(from: number, to: number) {
    if (from === to || from < 0 || to < 0 || from >= leftTabs.length || to >= leftTabs.length) return;
    const next = [...leftTabs];
    const [moved] = next.splice(from, 1);
    next.splice(to, 0, moved);
    patch({ left_tabs: next });
  }

  function toggleRightTab(id: RightTabId) {
    const visibleCount = rightTabs.filter((t) => t.visible).length;
    const target = rightTabs.find((t) => t.id === id);
    if (target?.visible && visibleCount <= 1) return;
    patch({ right_tabs: rightTabs.map((t) => (t.id === id ? { ...t, visible: !t.visible } : t)) });
  }

  function reorderRightTabs(from: number, to: number) {
    if (from === to || from < 0 || to < 0 || from >= rightTabs.length || to >= rightTabs.length) return;
    const next = [...rightTabs];
    const [moved] = next.splice(from, 1);
    next.splice(to, 0, moved);
    patch({ right_tabs: next });
  }

  function toggleActionItem(id: ActionItemId) {
    const visibleCount = actionItems.filter((a) => a.visible).length;
    const target = actionItems.find((a) => a.id === id);
    if (target?.visible && visibleCount <= 1) return;
    patch({ action_items: actionItems.map((a) => (a.id === id ? { ...a, visible: !a.visible } : a)) });
  }

  function reorderActionItems(from: number, to: number) {
    if (from === to || from < 0 || to < 0 || from >= actionItems.length || to >= actionItems.length) return;
    const next = [...actionItems];
    const [moved] = next.splice(from, 1);
    next.splice(to, 0, moved);
    patch({ action_items: next });
  }

  const KNOWN_APPS = ["Spotify", "Discord", "Brave", "Telegram", "Slack"];
  const TIMEZONES = [
    { id: "local", label: "System Local" },
    { id: "Asia/Jakarta", label: "WIB (Jakarta)" },
    { id: "Asia/Makassar", label: "WITA (Makassar)" },
    { id: "Asia/Jayapura", label: "WIT (Jayapura)" },
    { id: "UTC", label: "UTC" },
    { id: "Asia/Tokyo", label: "Tokyo (JST)" },
    { id: "Europe/London", label: "London (GMT/BST)" },
    { id: "America/New_York", label: "New York (EST/EDT)" },
  ];
  let activeTab = $state<TabId>("appearance");
  let monitors = $state<string[]>(["Auto", "eDP-1"]);
  let customApp = $state("");
  let geoQuery = $state("");
  let geoLoading = $state(false);
  let geoError = $state("");
  let geoResults = $state<Array<{ name: string; lat: number; lon: number }>>([]);

  const allMuteChips = $derived(Array.from(new Set([...KNOWN_APPS, ...settings.muted_apps])));

  function patch(partial: Partial<UserSettings>) {
    onUpdate({ ...settings, ...partial });
  }

  function toggleMutedApp(app: string) {
    const exists = settings.muted_apps.includes(app);
    const next = exists
      ? settings.muted_apps.filter((a) => a !== app)
      : [...settings.muted_apps, app];
    patch({ muted_apps: next });
  }

  function addCustomMute(e: SubmitEvent) {
    e.preventDefault();
    const clean = customApp.trim();
    if (!clean) return;
    if (!settings.muted_apps.includes(clean)) {
      patch({ muted_apps: [...settings.muted_apps, clean] });
    }
    customApp = "";
  }

  async function searchLocation(e: SubmitEvent) {
    e.preventDefault();
    const q = geoQuery.trim();
    if (!q) return;
    geoLoading = true;
    geoError = "";
    try {
      const res = await fetch(
        `https://nominatim.openstreetmap.org/search?format=json&q=${encodeURIComponent(q)}&limit=4`,
        { headers: { Accept: "application/json" } },
      );
      const data = (await res.json()) as Array<{ display_name: string; lat: string; lon: string }>;
      geoResults = data.map((d) => ({
        name: d.display_name.split(",").slice(0, 2).join(", "),
        lat: Number(d.lat),
        lon: Number(d.lon),
      }));
      if (geoResults.length === 0) geoError = "Lokasi tidak ditemukan";
    } catch {
      geoError = "Gagal mencari lokasi OSM";
    } finally {
      geoLoading = false;
    }
  }

  function useGpsLocation() {
    if (typeof navigator === "undefined" || !navigator.geolocation) {
      geoError = "GPS tidak tersedia di browser ini";
      return;
    }
    geoLoading = true;
    geoError = "";
    navigator.geolocation.getCurrentPosition(
      async (pos) => {
        const lat = Number(pos.coords.latitude.toFixed(4));
        const lon = Number(pos.coords.longitude.toFixed(4));
        let city = `${lat}, ${lon}`;
        let tz = settings.clock_timezone;
        try {
          const [nomRes, wxRes] = await Promise.all([
            fetch(`https://nominatim.openstreetmap.org/reverse?format=json&lat=${lat}&lon=${lon}`),
            fetch(`https://api.open-meteo.com/v1/forecast?latitude=${lat}&longitude=${lon}&timezone=auto&forecast_days=1`),
          ]);
          const nom = (await nomRes.json()) as { address?: { city?: string; town?: string; county?: string; state?: string } };
          city = nom.address?.city ?? nom.address?.town ?? nom.address?.county ?? nom.address?.state ?? city;
          const wx = (await wxRes.json()) as { timezone?: string };
          if (wx.timezone) tz = wx.timezone;
        } catch {}
        patch({
          weather_city: city,
          weather_lat: lat,
          weather_lon: lon,
          weather_enabled: true,
          ...(settings.auto_location_sync ? { clock_timezone: tz } : {}),
        });
        geoLoading = false;
      },
      () => {
        geoError = "Izin GPS ditolak atau gagal";
        geoLoading = false;
      },
      { timeout: 6000 },
    );
  }

  const ACCENT_SWATCHES = ["#89b4fa", "#cba6f7", "#a6e3a1", "#fab387", "#f38ba8", "#94e2d5", "#f9e2af", "#f59e0b"];
  let sysTheme = $state<SystemThemePalette>({ source: "Default", primary: "#89b4fa", secondary: "#cba6f7", surface: "#111217" });
  let showAiKey = $state(false);
  let aiTesting = $state(false);
  let aiTestMsg = $state("");

  const OPENAI_PRESETS = [
    { label: "OpenAI", url: "https://api.openai.com/v1", model: "gpt-4o-mini" },
    { label: "OpenRouter", url: "https://openrouter.ai/api/v1", model: "google/gemini-2.5-flash" },
    { label: "Groq", url: "https://api.groq.com/openai/v1", model: "llama-3.3-70b-versatile" },
    { label: "DeepSeek", url: "https://api.deepseek.com/v1", model: "deepseek-chat" },
    { label: "Ollama", url: "http://localhost:11434/v1", model: "llama3.2" },
  ];

  async function testAiConnection() {
    aiTesting = true;
    aiTestMsg = "";
    try {
      const res = await invoke<string>("ask_ai", { prompt: "Reply with OK in 2 words." });
      aiTestMsg = `✓ ${res.slice(0, 80)}`;
    } catch (e) {
      aiTestMsg = `✗ ${String(e)}`;
    } finally {
      aiTesting = false;
    }
  }

  async function refreshSystemTheme() {
    const res = await safeInvoke<SystemThemePalette>("get_system_theme");
    if (res) sysTheme = res;
  }

  onMount(() => {
    void safeInvoke<string[]>("list_monitors").then((list) => {
      if (list && list.length > 0) monitors = list;
    });
    void safeInvoke<PluginManifest[]>("list_plugins").then((list) => {
      if (list) installedPlugins = list;
    });
    const unlistenPlug = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window
      ? listen("notch://plugins-reload", () => {
          void safeInvoke<PluginManifest[]>("list_plugins").then((list) => {
            if (list) installedPlugins = list;
          });
        })
      : null;
    void refreshSystemTheme();
    return () => {
      if (unlistenPlug) void unlistenPlug.then((fn) => fn());
    };
  });
</script>

{#snippet dialogBody()}
  <div
    class="modal"
    class:standalone
    role="dialog"
    aria-modal={!standalone}
    aria-label="GarudaNotch Settings"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => e.key === "Escape" && onClose()}
  >
    <aside class="sidebar">
      <div class="brand" data-tauri-drag-region>
        <GarudaLogo size={14} />
        <span>GarudaNotch</span>
      </div>
      <nav class="nav">
        {#each TABS as tab (tab.id)}
          <button class:active={activeTab === tab.id} onclick={() => (activeTab = tab.id)}>
            <Icon name={tab.icon} size={13} />
            <span>{tr(tab.labelKey)}</span>
          </button>
        {/each}
      </nav>
      <div class="mock-note">{standalone ? tr("settings.live") : tr("settings.preview")}</div>
    </aside>

    <div class="content">
      <header class="content-head" data-tauri-drag-region>
        <h2>{tr(TABS.find((t) => t.id === activeTab)?.labelKey ?? "settings.tab.appearance")}</h2>
        <button class="close-btn" onclick={onClose} aria-label="Close settings">
          <Icon name="close" size={13} />
        </button>
      </header>

      <div class="body">
        {#key activeTab}
          <div class="tab-pane">
            {#if activeTab === "appearance"}
          <div class="group-label">{tr("appearance.language")}</div>
          <div class="seg-track">
            <button type="button" class:selected={(settings.language ?? "en") === "en"} onclick={() => patch({ language: "en" })}>English (EN)</button>
            <button type="button" class:selected={settings.language === "id"} onclick={() => patch({ language: "id" })}>Bahasa Indonesia (ID)</button>
          </div>

          <div class="group-label">{tr("appearance.placement")}</div>
          <div class="cards-2">
            <button class="choice-card" class:selected={(settings.notch_placement ?? "docked") === "docked"} onclick={() => patch({ notch_placement: "docked" })}>
              <div class="swatch placement docked"><span></span></div>
              <div>
                <div class="c-title">{tr("appearance.docked")}</div>
                <div class="c-sub">{tr("appearance.dockedSub")}</div>
              </div>
            </button>
            <button class="choice-card" class:selected={settings.notch_placement === "floating"} onclick={() => patch({ notch_placement: "floating" })}>
              <div class="swatch placement floating"><span></span></div>
              <div>
                <div class="c-title">{tr("appearance.floating")}</div>
                <div class="c-sub">{tr("appearance.floatingSub")}</div>
              </div>
            </button>
          </div>

          <div class="group-label">{tr("appearance.style")}</div>
          <div class="cards-2">
            <button class="choice-card" class:selected={settings.notch_style === "black"} onclick={() => patch({ notch_style: "black" })}>
              <div class="swatch black"></div>
              <div>
                <div class="c-title">{tr("appearance.black")}</div>
                <div class="c-sub">{tr("appearance.blackSub")}</div>
              </div>
            </button>
            <button class="choice-card" class:selected={settings.notch_style === "theme"} onclick={() => patch({ notch_style: "theme" })}>
              <div class="swatch theme"></div>
              <div>
                <div class="c-title">{tr("appearance.theme")}</div>
                <div class="c-sub">{tr("appearance.themeSub")}</div>
              </div>
            </button>
          </div>

          <div class="group-label">{settings.language === "id" ? "Warna Aksen & Sinkronisasi Tema" : "Accent Color & Dynamic Theme Sync"}</div>
          <label class="toggle-row">
            <span>
              {settings.language === "id" ? "Auto Sync (Matugen / Pywal / Noctalia)" : "Auto Sync (Matugen / Pywal / Noctalia)"}
            </span>
            <input
              type="checkbox"
              checked={settings.accent_sync !== false}
              onchange={(e) => patch({ accent_sync: e.currentTarget.checked })}
            />
          </label>
          {#if settings.accent_sync !== false}
            <div class="theme-sync-bar">
              <span class="theme-dot" style:background={sysTheme.primary}></span>
              <span class="theme-info">{sysTheme.source} · <strong>{sysTheme.primary.toUpperCase()}</strong></span>
              <button type="button" class="reset-btn" onclick={() => void refreshSystemTheme()}>
                {settings.language === "id" ? "Segarkan" : "Refresh"}
              </button>
            </div>
          {:else}
            <div class="swatch-row">
              {#each ACCENT_SWATCHES as hex (hex)}
                <button
                  type="button"
                  class="accent-dot"
                  class:active={(settings.accent_color || "#89b4fa").toLowerCase() === hex}
                  style:background={hex}
                  aria-label={`Accent ${hex}`}
                  onclick={() => patch({ accent_color: hex })}
                ></button>
              {/each}
            </div>
          {/if}

          <div class="group-label">{tr("appearance.anim")}</div>
          <div class="seg-track">
            {#each ["snappy", "balanced", "smooth"] as sp}
              <button class:selected={settings.anim_speed === sp} onclick={() => patch({ anim_speed: sp as UserSettings["anim_speed"] })}>{sp}</button>
            {/each}
          </div>

          <div class="group-label">{tr("appearance.width")}</div>
          <div class="seg-track">
            {#each ["compact", "standard", "wide"] as w}
              <button class:selected={settings.notch_scale === w} onclick={() => patch({ notch_scale: w as UserSettings["notch_scale"] })}>{w}</button>
            {/each}
          </div>

        {:else if activeTab === "notch"}
          <div class="seg-track">
            <button type="button" class:selected={notchSub === "pill"} onclick={() => (notchSub = "pill")}>{tr("notch.sub.pill")}</button>
            <button type="button" class:selected={notchSub === "left"} onclick={() => (notchSub = "left")}>{tr("notch.sub.left")}</button>
            <button type="button" class:selected={notchSub === "right"} onclick={() => (notchSub = "right")}>{tr("notch.sub.right")}</button>
            <button type="button" class:selected={notchSub === "actions"} onclick={() => (notchSub = "actions")}>Actions</button>
          </div>

          {#if notchSub === "pill"}
            <div class="pill-preview-wrap">
              <div class="group-label">{tr("notch.preview")}</div>
              <div class="pill-preview">
                {#each pillItems as item (item.id)}
                  {#if item.mode !== "off"}
                    {@const pvMeta = getPillMeta(item.id)}
                    <span class="pv-chip" class:auto={item.mode === "auto"} title={`${pvMeta.label} (${item.mode})`}>
                      {#if item.id === "garuda"}
                        <GarudaLogo size={11} />
                      {:else if item.id === "clock"}
                        <span>11:15</span>
                      {:else if item.id === "cpu"}
                        <Icon name="cpu" size={10} color="#89b4fa" /><span>13%</span>
                      {:else if item.id === "ram"}
                        <Icon name="ram" size={10} color="#cba6f7" /><span>59%</span>
                      {:else if item.id === "disk"}
                        <Icon name="storage" size={10} color="#fab387" /><span>89%</span>
                      {:else if item.id === "battery"}
                        <Icon name="battery" size={10} color="#a6e3a1" /><span>82%</span>
                      {:else if pvMeta.icon}
                        <Icon name={pvMeta.icon} size={10} color={pvMeta.color} />
                      {/if}
                    </span>
                  {/if}
                {/each}
              </div>
            </div>

            <div class="row-between" style="margin-bottom:0;">
              <span class="group-label" style="margin:0;">Drag untuk urutkan ikon</span>
              <button type="button" class="reset-btn" onclick={resetPillItems}>Reset Default</button>
            </div>

            <div class="dnd-list">
              {#each pillItems as item, idx (item.id)}
                {@const meta = getPillMeta(item.id)}
                <div
                  class="dnd-row"
                  class:dragging={dragIdx === idx}
                  class:drop-over={overIdx === idx && dragIdx !== null && dragIdx !== idx}
                  draggable="true"
                  role="listitem"
                  ondragstart={(e) => {
                    dragIdx = idx;
                    if (e.dataTransfer) {
                      e.dataTransfer.effectAllowed = "move";
                      e.dataTransfer.setData("text/plain", item.id);
                    }
                  }}
                  ondragover={(e) => {
                    e.preventDefault();
                    overIdx = idx;
                  }}
                  ondragleave={() => {
                    if (overIdx === idx) overIdx = null;
                  }}
                  ondrop={(e) => {
                    e.preventDefault();
                    if (dragIdx !== null) reorderPill(dragIdx, idx);
                    dragIdx = null;
                    overIdx = null;
                  }}
                  ondragend={() => {
                    dragIdx = null;
                    overIdx = null;
                  }}
                >
                  <span class="drag-grip" title="Drag to reorder">⋮⋮</span>
                  <span class="dnd-icon">
                    {#if item.id === "garuda"}
                      <GarudaLogo size={11} />
                    {:else if meta.icon}
                      <Icon name={meta.icon} size={12} color={meta.color} />
                    {/if}
                  </span>
                  <div class="dnd-info">
                    <span class="dnd-name">{meta.label}</span>
                    <span class="dnd-hint">{meta.hint}</span>
                  </div>
                  <div class="mode-seg">
                    <button
                      type="button"
                      class:active={item.mode === "always"}
                      onclick={() => setPillMode(item.id, "always")}
                    >Always</button>
                    {#if meta.hasAuto}
                      <button
                        type="button"
                        class:active={item.mode === "auto"}
                        onclick={() => setPillMode(item.id, "auto")}
                      >Auto</button>
                    {/if}
                    <button
                      type="button"
                      class:active={item.mode === "off"}
                      class:off={item.mode === "off"}
                      onclick={() => setPillMode(item.id, "off")}
                    >Off</button>
                  </div>
                </div>
              {/each}
            </div>

          {:else if notchSub === "left"}
            <div class="row-between" style="margin-bottom:0;">
              <span class="group-label" style="margin:0;">Urutan & tampil/sembunyi tab kiri</span>
              <button type="button" class="reset-btn" onclick={() => patch({ left_tabs: DEFAULT_LEFT_TABS.map((t) => ({ ...t })) })}>Reset Default</button>
            </div>
            <div class="dnd-list">
              {#each leftTabs as item, idx (item.id)}
                {@const meta = getLeftTabMeta(item.id)}
                <div
                  class="dnd-row"
                  class:dragging={dragIdx === idx}
                  class:drop-over={overIdx === idx && dragIdx !== null && dragIdx !== idx}
                  draggable="true"
                  role="listitem"
                  ondragstart={(e) => {
                    dragIdx = idx;
                    if (e.dataTransfer) {
                      e.dataTransfer.effectAllowed = "move";
                      e.dataTransfer.setData("text/plain", item.id);
                    }
                  }}
                  ondragover={(e) => { e.preventDefault(); overIdx = idx; }}
                  ondragleave={() => { if (overIdx === idx) overIdx = null; }}
                  ondrop={(e) => {
                    e.preventDefault();
                    if (dragIdx !== null) reorderLeftTabs(dragIdx, idx);
                    dragIdx = null;
                    overIdx = null;
                  }}
                  ondragend={() => { dragIdx = null; overIdx = null; }}
                >
                  <span class="drag-grip" title="Drag to reorder">⋮⋮</span>
                  <span class="dnd-icon"><Icon name={meta.icon} size={12} color={meta.color} /></span>
                  <div class="dnd-info">
                    <span class="dnd-name">{meta.label}</span>
                  </div>
                  <div class="mode-seg">
                    <button type="button" class:active={item.visible} onclick={() => !item.visible && toggleLeftTab(item.id)}>Show</button>
                    <button type="button" class:active={!item.visible} class:off={!item.visible} onclick={() => item.visible && toggleLeftTab(item.id)}>Hide</button>
                  </div>
                </div>
              {/each}
            </div>

          {:else if notchSub === "right"}
            <div class="row-between" style="margin-bottom:0;">
              <span class="group-label" style="margin:0;">Urutan & tampil/sembunyi tab kanan</span>
              <button type="button" class="reset-btn" onclick={() => patch({ right_tabs: DEFAULT_RIGHT_TABS.map((t) => ({ ...t })) })}>Reset Default</button>
            </div>
            <div class="dnd-list">
              {#each rightTabs as item, idx (item.id)}
                {@const meta = getRightTabMeta(item.id)}
                <div
                  class="dnd-row"
                  class:dragging={dragIdx === idx}
                  class:drop-over={overIdx === idx && dragIdx !== null && dragIdx !== idx}
                  draggable="true"
                  role="listitem"
                  ondragstart={(e) => {
                    dragIdx = idx;
                    if (e.dataTransfer) {
                      e.dataTransfer.effectAllowed = "move";
                      e.dataTransfer.setData("text/plain", item.id);
                    }
                  }}
                  ondragover={(e) => { e.preventDefault(); overIdx = idx; }}
                  ondragleave={() => { if (overIdx === idx) overIdx = null; }}
                  ondrop={(e) => {
                    e.preventDefault();
                    if (dragIdx !== null) reorderRightTabs(dragIdx, idx);
                    dragIdx = null;
                    overIdx = null;
                  }}
                  ondragend={() => { dragIdx = null; overIdx = null; }}
                >
                  <span class="drag-grip" title="Drag to reorder">⋮⋮</span>
                  <span class="dnd-icon"><Icon name={meta.icon} size={12} color={meta.color} /></span>
                  <div class="dnd-info">
                    <span class="dnd-name">{meta.label}</span>
                  </div>
                  <div class="mode-seg">
                    <button type="button" class:active={item.visible} onclick={() => !item.visible && toggleRightTab(item.id)}>Show</button>
                    <button type="button" class:active={!item.visible} class:off={!item.visible} onclick={() => item.visible && toggleRightTab(item.id)}>Hide</button>
                  </div>
                </div>
              {/each}
            </div>

          {:else}
            <div class="row-between" style="margin-bottom:0;">
              <span class="group-label" style="margin:0;">Urutan & tampil/sembunyi Action Center</span>
              <button type="button" class="reset-btn" onclick={() => patch({ action_items: DEFAULT_ACTION_ITEMS.map((a) => ({ ...a })) })}>Reset Default</button>
            </div>
            <div class="dnd-list">
              {#each actionItems as item, idx (item.id)}
                {@const meta = getActionItemMeta(item.id)}
                <div
                  class="dnd-row"
                  class:dragging={dragIdx === idx}
                  class:drop-over={overIdx === idx && dragIdx !== null && dragIdx !== idx}
                  draggable="true"
                  role="listitem"
                  ondragstart={(e) => {
                    dragIdx = idx;
                    if (e.dataTransfer) {
                      e.dataTransfer.effectAllowed = "move";
                      e.dataTransfer.setData("text/plain", item.id);
                    }
                  }}
                  ondragover={(e) => { e.preventDefault(); overIdx = idx; }}
                  ondragleave={() => { if (overIdx === idx) overIdx = null; }}
                  ondrop={(e) => {
                    e.preventDefault();
                    if (dragIdx !== null) reorderActionItems(dragIdx, idx);
                    dragIdx = null;
                    overIdx = null;
                  }}
                  ondragend={() => { dragIdx = null; overIdx = null; }}
                >
                  <span class="drag-grip" title="Drag to reorder">⋮⋮</span>
                  <span class="dnd-icon"><Icon name={meta.icon} size={12} color={meta.color} /></span>
                  <div class="dnd-info">
                    <span class="dnd-name">{meta.label}</span>
                  </div>
                  <div class="mode-seg">
                    <button type="button" class:active={item.visible} onclick={() => !item.visible && toggleActionItem(item.id)}>Show</button>
                    <button type="button" class:active={!item.visible} class:off={!item.visible} onclick={() => item.visible && toggleActionItem(item.id)}>Hide</button>
                  </div>
                </div>
              {/each}
            </div>
          {/if}

        {:else if activeTab === "launcher"}
          <div class="row-between" style="margin-bottom:0;">
            <span class="group-label" style="margin:0;">
              {settings.language === "id" ? "Siklus Mode Super+Space (Drag untuk urutkan)" : "Super+Space Mode Cycle (Drag to reorder)"}
            </span>
            <button
              type="button"
              class="reset-btn"
              onclick={() => patch({ launcher_modes: DEFAULT_LAUNCHER_MODES.map((m) => ({ ...m })) })}
            >{tr("notch.reset")}</button>
          </div>
          <div class="dnd-list">
            {#each launcherModes as item, idx (item.id)}
              {@const meta = LAUNCHER_MODE_META[item.id]}
              <div
                class="dnd-row"
                class:dragging={dragIdx === idx}
                class:drop-over={overIdx === idx && dragIdx !== null && dragIdx !== idx}
                draggable="true"
                role="listitem"
                ondragstart={(e) => {
                  dragIdx = idx;
                  if (e.dataTransfer) {
                    e.dataTransfer.effectAllowed = "move";
                    e.dataTransfer.setData("text/plain", item.id);
                  }
                }}
                ondragover={(e) => { e.preventDefault(); overIdx = idx; }}
                ondragleave={() => { if (overIdx === idx) overIdx = null; }}
                ondrop={(e) => {
                  e.preventDefault();
                  if (dragIdx !== null) reorderLauncherModes(dragIdx, idx);
                  dragIdx = null;
                  overIdx = null;
                }}
                ondragend={() => { dragIdx = null; overIdx = null; }}
              >
                <span class="drag-grip" title="Drag to reorder">⋮⋮</span>
                <span class="dnd-icon"><Icon name={meta.icon} size={12} color={meta.color} /></span>
                <div class="dnd-info">
                  <span class="dnd-name">{meta.label}</span>
                  <span class="dnd-hint">{meta.hint}</span>
                </div>
                <div class="mode-seg">
                  <button type="button" class:active={item.visible} onclick={() => !item.visible && toggleLauncherMode(item.id)}>{tr("notch.show")}</button>
                  <button type="button" class:active={!item.visible} class:off={!item.visible} onclick={() => item.visible && toggleLauncherMode(item.id)}>{tr("notch.hide")}</button>
                </div>
              </div>
            {/each}
          </div>

          <div class="group-label">{settings.language === "id" ? "Fitur Pintar di Mode Apps" : "Apps Mode Smart Features"}</div>
          <label class="toggle-row">
            <span>{settings.language === "id" ? "Kalkulator & Konversi Satuan (25*4, 32 c to f)" : "Calculator & Unit Converter (25*4, 32 c to f)"}</span>
            <input type="checkbox" checked={settings.launcher_calc !== false} onchange={(e) => patch({ launcher_calc: e.currentTarget.checked })} />
          </label>
          <label class="toggle-row">
            <span>{settings.language === "id" ? "Aksi Cepat Sistem (!lock, !shot, !mixer, ...)" : "Quick System Actions (!lock, !shot, !mixer, ...)"}</span>
            <input type="checkbox" checked={settings.launcher_actions !== false} onchange={(e) => patch({ launcher_actions: e.currentTarget.checked })} />
          </label>
          <label class="toggle-row">
            <span>{settings.language === "id" ? "Terminal Runner (> btop, daftar $PATH bin)" : "Terminal Runner (> btop, $PATH bin list)"}</span>
            <input type="checkbox" checked={settings.launcher_terminal !== false} onchange={(e) => patch({ launcher_terminal: e.currentTarget.checked })} />
          </label>
          <label class="toggle-row">
            <span>{settings.language === "id" ? "Pencarian Web & URL (g query, https://...)" : "Web Search & URLs (g query, https://...)"}</span>
            <input type="checkbox" checked={settings.launcher_web !== false} onchange={(e) => patch({ launcher_web: e.currentTarget.checked })} />
          </label>
          <label class="toggle-row">
            <span>{settings.language === "id" ? "Snippets / Command Vault (;docker, ;git, ...)" : "Snippets / Command Vault (;docker, ;git, ...)"}</span>
            <input type="checkbox" checked={settings.launcher_snippets !== false} onchange={(e) => patch({ launcher_snippets: e.currentTarget.checked })} />
          </label>

        {:else if activeTab === "plugins"}
          <PluginsSettingsTab lang={settings.language} />

        {:else if activeTab === "ai"}
          <label class="toggle-row">
            <span>{settings.language === "id" ? "Aktifkan AI Assistant di Launcher (?ai & fallback)" : "Enable AI Assistant in Launcher (?ai & fallback)"}</span>
            <input type="checkbox" checked={settings.ai_enabled === true} onchange={(e) => patch({ ai_enabled: e.currentTarget.checked })} />
          </label>

          {#if settings.ai_enabled === true}
          <div class="group-label">{settings.language === "id" ? "Provider AI" : "AI Provider"}</div>
          <div class="seg-track">
            <button
              type="button"
              class:selected={(settings.ai_provider || "gemini") === "gemini"}
              onclick={() => patch({ ai_provider: "gemini", ai_model: settings.ai_model?.startsWith("gemini") ? settings.ai_model : "gemini-2.5-flash" })}
            >Gemini API</button>
            <button
              type="button"
              class:selected={settings.ai_provider === "openai"}
              onclick={() => patch({ ai_provider: "openai", ai_model: !settings.ai_model || settings.ai_model.startsWith("gemini") ? "gpt-4o-mini" : settings.ai_model })}
            >OpenAI Compatible</button>
          </div>

          {#if settings.ai_provider === "openai"}
            <div class="group-label">{settings.language === "id" ? "Preset Endpoint" : "Quick Endpoint Presets"}</div>
            <div class="chips">
              {#each OPENAI_PRESETS as p (p.label)}
                <button
                  type="button"
                  class="chip"
                  class:term-on={settings.ai_base_url === p.url}
                  onclick={() => patch({ ai_base_url: p.url, ai_model: p.model })}
                >{p.label}</button>
              {/each}
            </div>

            <div class="group-label">Base URL</div>
            <div class="mute-add">
              <input
                type="text"
                placeholder="https://api.openai.com/v1"
                value={settings.ai_base_url || "https://api.openai.com/v1"}
                onchange={(e) => patch({ ai_base_url: e.currentTarget.value.trim() })}
              />
            </div>
          {/if}

          <div class="group-label">API Key {settings.ai_provider === "openai" ? "(opsional untuk Ollama lokal)" : ""}</div>
          <div class="mute-add">
            <input
              type={showAiKey ? "text" : "password"}
              placeholder={settings.ai_provider === "openai" ? "sk-..." : "AIza..."}
              value={settings.ai_api_key || ""}
              onchange={(e) => patch({ ai_api_key: e.currentTarget.value.trim() })}
            />
            <button type="button" onclick={() => (showAiKey = !showAiKey)}>
              {showAiKey ? (settings.language === "id" ? "Sembunyi" : "Hide") : (settings.language === "id" ? "Lihat" : "Show")}
            </button>
          </div>

          <div class="group-label">Model</div>
          <div class="mute-add">
            <input
              type="text"
              placeholder={settings.ai_provider === "openai" ? "gpt-4o-mini" : "gemini-2.5-flash"}
              value={settings.ai_model || "gemini-2.5-flash"}
              onchange={(e) => patch({ ai_model: e.currentTarget.value.trim() })}
            />
            <button type="button" class="gps-btn" disabled={aiTesting} onclick={() => void testAiConnection()}>
              {aiTesting ? "..." : (settings.language === "id" ? "Tes AI" : "Test AI")}
            </button>
          </div>
          {#if (settings.ai_provider || "gemini") === "gemini"}
            <div class="chips">
              {#each ["gemini-2.5-flash", "gemini-2.5-pro", "gemini-2.0-flash"] as m (m)}
                <button
                  type="button"
                  class="chip"
                  class:term-on={settings.ai_model === m}
                  onclick={() => patch({ ai_model: m })}
                >{m}</button>
              {/each}
            </div>
          {/if}
          {#if aiTestMsg}
            <div class="path-box" style:color={aiTestMsg.startsWith("✓") ? "#a6e3a1" : "#f38ba8"}>{aiTestMsg}</div>
          {/if}
          <div class="hint">
            {settings.language === "id"
              ? "Di Super+Space (Apps): ketik ? pertanyaan untuk tanya AI langsung, atau ketik apa saja yang tidak cocok dengan nama app untuk opsi Search Google / Tanya AI."
              : "In Super+Space (Apps): type ? your question to ask AI directly, or type anything with no matching app to pick Search Google or Ask AI."}
          </div>
          {:else}
            <div class="hint">
              {settings.language === "id"
                ? "AI Assistant nonaktif secara default. Aktifkan toggle di atas untuk mengatur Gemini API atau OpenAI Compatible."
                : "AI Assistant is off by default. Enable the toggle above to configure Gemini API or any OpenAI-compatible endpoint."}
            </div>
          {/if}

        {:else if activeTab === "behavior"}
          <div class="field">
            <div class="row-between"><span>Hover Intent Delay</span><span class="val">{settings.hover_delay_ms}ms</span></div>
            <Slider value={settings.hover_delay_ms} min={0} max={300} step={10} onChange={(v) => patch({ hover_delay_ms: v })} ariaLabel="Hover delay" />
          </div>
          <div class="field">
            <div class="row-between"><span>OSD Banner Duration</span><span class="val">{(settings.osd_duration_ms / 1000).toFixed(1)}s</span></div>
            <Slider value={settings.osd_duration_ms} min={800} max={4000} step={100} gradient="linear-gradient(90deg, #89b4fa, #94e2d5)" onChange={(v) => patch({ osd_duration_ms: v })} ariaLabel="Banner duration" />
          </div>
          <div class="field">
            <div class="row-between">
              <span>{settings.language === "id" ? "Panjang Bar Volume & Brightness" : "Volume & Brightness Bar Length"}</span>
              <span class="val">{settings.osd_bar_width ?? 180}px</span>
            </div>
            <Slider value={settings.osd_bar_width ?? 180} min={80} max={320} step={10} gradient="linear-gradient(90deg, #f5c2e7, #f9e2af)" onChange={(v) => patch({ osd_bar_width: v })} ariaLabel="Volume and Brightness bar length" />
          </div>
          <label class="toggle-row">
            <span>Middle-click compact pill to Play/Pause</span>
            <input type="checkbox" checked={settings.gesture_middle} onchange={(e) => patch({ gesture_middle: e.currentTarget.checked })} />
          </label>
          <label class="toggle-row">
            <span>Scroll compact pill for Volume / Track</span>
            <input type="checkbox" checked={settings.gesture_wheel} onchange={(e) => patch({ gesture_wheel: e.currentTarget.checked })} />
          </label>

        {:else if activeTab === "notifications"}
          <label class="toggle-row">
            <span>Do Not Disturb (Silence all OSD banners)</span>
            <input type="checkbox" checked={settings.dnd} onchange={(e) => patch({ dnd: e.currentTarget.checked })} />
          </label>
          <label class="toggle-row">
            <span>Show Media track change in pill</span>
            <input type="checkbox" checked={settings.media_osd} onchange={(e) => patch({ media_osd: e.currentTarget.checked })} />
          </label>
          <label class="toggle-row">
            <span>Show Camera & Mic alerts in pill</span>
            <input type="checkbox" checked={settings.privacy_osd} onchange={(e) => patch({ privacy_osd: e.currentTarget.checked })} />
          </label>
          <label class="toggle-row">
            <span>Workspace switch indicator (Niri)</span>
            <input type="checkbox" checked={settings.workspace_osd} onchange={(e) => patch({ workspace_osd: e.currentTarget.checked })} />
          </label>
          <label class="toggle-row">
            <span>Battery & charger alerts</span>
            <input type="checkbox" checked={settings.battery_osd} onchange={(e) => patch({ battery_osd: e.currentTarget.checked })} />
          </label>
          <label class="toggle-row">
            <span>Bluetooth connect / disconnect</span>
            <input type="checkbox" checked={settings.bt_osd} onchange={(e) => patch({ bt_osd: e.currentTarget.checked })} />
          </label>
          <label class="toggle-row">
            <span>Downloads & USB drive watcher</span>
            <input type="checkbox" checked={settings.watcher_osd} onchange={(e) => patch({ watcher_osd: e.currentTarget.checked })} />
          </label>
          <div class="group-label">Mute App OSD</div>
          <form class="mute-add" onsubmit={addCustomMute}>
            <input type="text" placeholder="Add app name to mute..." bind:value={customApp} />
            <button type="submit">+</button>
          </form>
          <div class="chips">
            {#each allMuteChips as app}
              {@const isMuted = settings.muted_apps.includes(app)}
              <button class="chip" class:muted={isMuted} onclick={() => toggleMutedApp(app)}>
                {app} {isMuted ? "(Muted)" : ""}
              </button>
            {/each}
          </div>

        {:else if activeTab === "system"}
          <label class="toggle-row">
            <span>Auto-refresh Timezone & Weather by GPS</span>
            <input
              type="checkbox"
              checked={settings.auto_location_sync}
              onchange={(e) => {
                const on = e.currentTarget.checked;
                patch({ auto_location_sync: on });
                if (on) useGpsLocation();
              }}
            />
          </label>

          <div class="group-label">Clock Timezone</div>
          <select class="tz-select" value={settings.clock_timezone} disabled={settings.auto_location_sync} onchange={(e) => patch({ clock_timezone: e.currentTarget.value })}>
            {#each TIMEZONES as tz (tz.id)}
              <option value={tz.id}>{tz.label}</option>
            {/each}
            {#if !TIMEZONES.some((t) => t.id === settings.clock_timezone)}
              <option value={settings.clock_timezone}>{settings.clock_timezone} (GPS)</option>
            {/if}
          </select>

          <div class="group-label">Weather (Open-Meteo + OSM)</div>
          <label class="toggle-row">
            <span>Show Weather Pill ({settings.weather_city})</span>
            <input type="checkbox" checked={settings.weather_enabled} onchange={(e) => patch({ weather_enabled: e.currentTarget.checked })} />
          </label>
          <form class="mute-add" onsubmit={searchLocation}>
            <input type="text" placeholder="Search city / area (OSM)..." bind:value={geoQuery} />
            <button type="submit" disabled={geoLoading}>{geoLoading ? "..." : "Find"}</button>
            <button type="button" class="gps-btn" onclick={useGpsLocation} disabled={geoLoading}>GPS</button>
          </form>
          {#if geoError}<div class="geo-err">{geoError}</div>{/if}
          {#if geoResults.length > 0}
            <div class="chips">
              {#each geoResults as loc}
                <button class="chip" onclick={() => { patch({ weather_city: loc.name, weather_lat: loc.lat, weather_lon: loc.lon, weather_enabled: true }); geoResults = []; }}>
                  {loc.name}
                </button>
              {/each}
            </div>
          {/if}

          <div class="group-label">{settings.language === "id" ? "Terminal Default (Launcher >)" : "Default Terminal (Launcher >)"}</div>
          <div class="chips">
            {#each ["kitty", "ghostty", "alacritty", "foot", "wezterm", "konsole", "gnome-terminal"] as term}
              <button
                type="button"
                class="chip"
                class:term-on={(settings.terminal_app || "kitty") === term}
                onclick={() => patch({ terminal_app: term })}
              >{term}</button>
            {/each}
          </div>
          <input
            class="tz-select"
            type="text"
            placeholder="Custom terminal binary (e.g. kitty, foot, ghostty)"
            value={settings.terminal_app || "kitty"}
            oninput={(e) => patch({ terminal_app: (e.currentTarget as HTMLInputElement).value.trim() || "kitty" })}
          />

          <div class="group-label">Target Monitor</div>
          <div class="seg-row">
            {#each monitors as m}
              <button class:selected={settings.target_monitor === m} onclick={() => patch({ target_monitor: m })}>{m}</button>
            {/each}
          </div>
          <div class="group-label">Storage Paths</div>
          <div class="path-box">~/.config/garuda-notch/settings.json</div>
          <div class="path-box">~/.config/garuda-notch/agenda.json</div>

        {:else}
          <div class="about-card">
            <div class="about-title">GarudaNotch v1.1.0</div>
            <div class="about-sub">Cross-platform living notch built with Tauri v2, Rust, and Svelte 5.</div>
            <div class="about-meta">Repository: github.com/garudabase/garuda-notch</div>
          </div>
        {/if}
          </div>
        {/key}
      </div>
    </div>
  </div>
{/snippet}

{#if standalone}
  <div class="standalone-wrap">
    {@render dialogBody()}
  </div>
{:else}
  <div
    class="modal-backdrop"
    role="presentation"
    onclick={onClose}
    onkeydown={(e) => e.key === "Escape" && onClose()}
  >
    {@render dialogBody()}
  </div>
{/if}

<style>
  .standalone-wrap { width: 100vw; height: 100vh; display: flex; }
  .modal-backdrop {
    position: fixed; inset: 0; z-index: 50;
    background: rgba(0, 0, 0, 0.45);
    display: flex; align-items: center; justify-content: center;
    animation: fade 140ms ease-out;
  }
  @keyframes fade { from { opacity: 0; } to { opacity: 1; } }

  .modal {
    width: 580px; max-width: 92vw; height: 390px;
    background: #141318; border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 16px; box-shadow: 0 24px 64px rgba(0, 0, 0, 0.65);
    display: flex; overflow: hidden; color: #eae2d4;
    animation: modalIn 240ms cubic-bezier(0.32, 1.24, 0.58, 1);
  }
  .modal.standalone { width: 100%; max-width: none; height: 100%; box-shadow: none; }
  @keyframes modalIn {
    from { opacity: 0; filter: blur(6px); transform: scale(0.93) translateY(10px); }
    to { opacity: 1; filter: blur(0); transform: scale(1) translateY(0); }
  }
  .tab-pane {
    display: flex; flex-direction: column; gap: 11px;
    animation: tabIn 210ms cubic-bezier(0.32, 1.2, 0.6, 1);
  }
  @keyframes tabIn {
    from { opacity: 0; filter: blur(4px); transform: translateY(6px); }
    to { opacity: 1; filter: blur(0); transform: translateY(0); }
  }

  .sidebar {
    width: 168px; flex-shrink: 0; padding: 14px 10px;
    background: rgba(255, 255, 255, 0.03); border-right: 1px solid rgba(255, 255, 255, 0.08);
    display: flex; flex-direction: column; gap: 12px;
  }
  .brand { display: flex; align-items: center; gap: 8px; padding: 2px 8px; font-size: 12px; font-weight: 700; cursor: grab; }
  .nav { display: flex; flex-direction: column; gap: 4px; flex: 1; }
  .nav button {
    display: flex; align-items: center; gap: 8px; padding: 8px 10px; border: none; border-radius: 9px;
    background: transparent; color: #9e9689; font: inherit; font-size: 11px; font-weight: 600;
    cursor: pointer; text-align: left;
    transition: transform 160ms cubic-bezier(0.34, 1.56, 0.64, 1), background 120ms, color 120ms;
  }
  .nav button:hover { background: rgba(255, 255, 255, 0.08); color: #eae2d4; transform: translateX(2px); }
  .nav button:active { transform: scale(0.95); }
  .nav button.active { background: rgba(137, 180, 250, 0.18); color: #89b4fa; }
  .mock-note { font-size: 9px; color: #7a7368; padding: 0 8px; }

  .content { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .content-head {
    display: flex; justify-content: space-between; align-items: center;
    padding: 14px 18px 10px; border-bottom: 1px solid rgba(255, 255, 255, 0.07);
    cursor: grab;
  }
  .content-head h2 { margin: 0; font-size: 13px; font-weight: 700; pointer-events: none; }
  .close-btn {
    width: 26px; height: 26px; border-radius: 8px; border: none;
    background: rgba(255, 255, 255, 0.08); color: #eae2d4; cursor: pointer;
    display: inline-flex; align-items: center; justify-content: center;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), background 120ms, color 120ms;
  }
  .close-btn:hover { background: rgba(243, 139, 168, 0.22); color: #f38ba8; transform: scale(1.06); }
  .close-btn:active { transform: scale(0.9); }

  .body { flex: 1; padding: 14px 18px; overflow-y: auto; display: flex; flex-direction: column; gap: 11px; font-size: 11px; }
  .group-label { font-size: 10px; font-weight: 700; color: #9e9689; text-transform: uppercase; letter-spacing: 0.4px; margin-top: 2px; }
  .cards-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .choice-card {
    display: flex; align-items: center; gap: 10px; padding: 10px; border-radius: 10px; text-align: left;
    background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.1);
    color: inherit; font: inherit; cursor: pointer;
    transition: transform 170ms cubic-bezier(0.34, 1.56, 0.64, 1), background 120ms, border-color 140ms;
  }
  .choice-card:hover { background: rgba(255, 255, 255, 0.09); transform: translateY(-1px); }
  .choice-card:active { transform: scale(0.96); }
  .choice-card.selected { border-color: #89b4fa; background: rgba(137, 180, 250, 0.12); }
  .swatch { width: 22px; height: 22px; border-radius: 6px; border: 1px solid rgba(255, 255, 255, 0.2); flex-shrink: 0; }
  .swatch.black { background: #000000; }
  .swatch.theme { background: linear-gradient(135deg, #1e1e2e, #cba6f7); }
  .swatch.placement {
    background: rgba(255, 255, 255, 0.08); display: flex; justify-content: center; overflow: hidden;
  }
  .swatch.placement.docked { align-items: flex-start; }
  .swatch.placement.docked span { width: 14px; height: 6px; background: #eae2d4; border-radius: 0 0 4px 4px; }
  .swatch.placement.floating { align-items: flex-start; padding-top: 4px; }
  .swatch.placement.floating span { width: 14px; height: 6px; background: #89b4fa; border-radius: 999px; }
  .c-title { font-size: 11px; font-weight: 700; }
  .c-sub { font-size: 9px; color: #9e9689; margin-top: 2px; }

  .seg-track {
    display: flex; gap: 3px; padding: 3px; border-radius: 10px;
    background: rgba(0, 0, 0, 0.38); border: 1px solid rgba(255, 255, 255, 0.08);
  }
  .seg-track button {
    flex: 1; padding: 6px 8px; border-radius: 7px; border: none;
    background: transparent; color: #9e9689; font: inherit; font-size: 10px; font-weight: 700;
    text-transform: capitalize; cursor: pointer;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), background 140ms, color 140ms, box-shadow 140ms;
  }
  .seg-track button:hover { color: #eae2d4; }
  .seg-track button:active { transform: scale(0.94); }
  .seg-track button.selected {
    background: rgba(137, 180, 250, 0.22); color: #89b4fa;
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.35), inset 0 0 0 1px rgba(137, 180, 250, 0.32);
  }

  .seg-row { display: flex; gap: 6px; flex-wrap: wrap; }
  .seg-row button {
    flex: 1; min-width: 80px; padding: 7px 10px; border-radius: 8px;
    background: rgba(255, 255, 255, 0.06); border: 1px solid rgba(255, 255, 255, 0.1);
    color: #eae2d4; font: inherit; font-size: 10px; font-weight: 700; text-transform: capitalize; cursor: pointer;
  }
  .seg-row button.selected { border-color: #89b4fa; background: rgba(137, 180, 250, 0.18); color: #89b4fa; }

  .field { background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 10px; padding: 10px 12px; }
  .row-between { display: flex; justify-content: space-between; margin-bottom: 4px; font-weight: 600; }
  .val { color: #89b4fa; font-size: 10px; }

  .toggle-row {
    display: flex; justify-content: space-between; align-items: center; gap: 10px;
    padding: 9px 11px; border-radius: 9px; background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.08); cursor: pointer;
  }
  .toggle-row input { accent-color: #89b4fa; cursor: pointer; }

  .chips { display: flex; gap: 6px; flex-wrap: wrap; }
  .mute-add { display: flex; gap: 6px; }
  .mute-add input { flex: 1; background: rgba(255, 255, 255, 0.06); border: 1px solid rgba(255, 255, 255, 0.12); border-radius: 8px; padding: 6px 9px; color: #eae2d4; font: inherit; font-size: 10px; outline: none; }
  .mute-add input:focus { border-color: #89b4fa; }
  .mute-add button { padding: 0 10px; border: none; border-radius: 8px; background: rgba(137, 180, 250, 0.22); color: #89b4fa; font: inherit; font-size: 10px; font-weight: 700; cursor: pointer; }
  .mute-add button.gps-btn { background: rgba(166, 227, 161, 0.2); color: #a6e3a1; }
  .tz-select {
    width: 100%; background: rgba(255, 255, 255, 0.06); border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 8px; padding: 7px 9px; color: #eae2d4; font: inherit; font-size: 10.5px; outline: none;
  }
  .tz-select option { background: #141318; color: #eae2d4; }
  .geo-err { font-size: 10px; color: #f38ba8; }
  .chip {
    padding: 5px 10px; border-radius: 999px; border: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(255, 255, 255, 0.07); color: #eae2d4; font: inherit; font-size: 10px; cursor: pointer;
  }
  .chip.muted { border-color: rgba(243, 139, 168, 0.4); background: rgba(243, 139, 168, 0.16); color: #f38ba8; }
  .chip.term-on { border-color: rgba(137, 180, 250, 0.45); background: rgba(137, 180, 250, 0.2); color: #89b4fa; font-weight: 700; }
  .path-box { padding: 7px 10px; border-radius: 7px; background: rgba(0, 0, 0, 0.35); color: #9e9689; font-size: 10px; }
  .about-card { padding: 14px; border-radius: 10px; background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.08); display: flex; flex-direction: column; gap: 6px; }
  .about-title { font-size: 13px; font-weight: 700; color: #89b4fa; }
  .about-sub { font-size: 11px; color: #eae2d4; line-height: 1.45; }
  .about-meta { font-size: 10px; color: #9e9689; margin-top: 4px; }

  .pill-preview-wrap { display: flex; flex-direction: column; gap: 6px; align-items: center; }
  .pill-preview {
    display: inline-flex; align-items: center; gap: 7px; padding: 5px 14px;
    background: #000000; border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 999px; min-height: 26px; font-size: 10px; font-weight: 700;
  }
  .pv-chip { display: inline-flex; align-items: center; gap: 3px; color: #eae2d4; }
  .pv-chip.auto { opacity: 0.55; }
  .reset-btn {
    background: none; border: none; color: #89b4fa; font: inherit; font-size: 9.5px; font-weight: 700; cursor: pointer;
  }
  .reset-btn:hover { text-decoration: underline; }

  .dnd-list { display: flex; flex-direction: column; gap: 5px; }
  .dnd-row {
    display: flex; align-items: center; gap: 8px; padding: 6px 8px;
    background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 9px; cursor: grab; transition: border-color 120ms, background 120ms, opacity 120ms;
  }
  .dnd-row:active { cursor: grabbing; }
  .dnd-row.dragging { opacity: 0.45; }
  .dnd-row.drop-over { border-color: #89b4fa; background: rgba(137, 180, 250, 0.12); }
  .drag-grip { color: #7a7368; font-size: 11px; letter-spacing: -1px; user-select: none; }
  .dnd-icon { width: 18px; display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; }
  .dnd-info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 1px; }
  .dnd-name { font-size: 10.5px; font-weight: 700; color: #eae2d4; }
  .dnd-hint { font-size: 8.5px; color: #9e9689; }
  .mode-seg {
    display: inline-flex; gap: 2px; background: rgba(0, 0, 0, 0.28); padding: 2px; border-radius: 7px;
  }
  .mode-seg button {
    border: none; background: transparent; color: #9e9689; font: inherit; font-size: 9px; font-weight: 700;
    padding: 3px 6px; border-radius: 5px; cursor: pointer; transition: background 120ms, color 120ms;
  }
  .mode-seg button.active { background: rgba(137, 180, 250, 0.22); color: #89b4fa; }
  .mode-seg button.active.off { background: rgba(243, 139, 168, 0.2); color: #f38ba8; }
  .theme-sync-bar {
    display: flex; align-items: center; gap: 8px; padding: 7px 10px; border-radius: 8px;
    background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.08);
  }
  .theme-dot { width: 14px; height: 14px; border-radius: 50%; flex-shrink: 0; border: 1px solid rgba(255, 255, 255, 0.28); }
  .theme-info { flex: 1; font-size: 10px; color: #c3c7cf; }
  .theme-info strong { color: #eae2d4; font-family: monospace; }
  .swatch-row { display: flex; align-items: center; gap: 8px; padding: 4px 2px; }
  .accent-dot {
    width: 22px; height: 22px; border-radius: 50%; border: 2px solid transparent; cursor: pointer;
    transition: transform 120ms, border-color 120ms;
  }
  .accent-dot:hover { transform: scale(1.12); }
  .accent-dot.active { border-color: #ffffff; transform: scale(1.12); }
</style>
