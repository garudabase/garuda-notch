<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
  import {
    copyDroppedData,
    DEFAULT_SETTINGS,
    normalizeLauncherModes,
    normalizeLeftTabs,
    normalizePillItems,
    normalizeRightTabs,
    normalizeActionItems,
    safeInvoke,
    type AgendaItem,
    type FastOsdState,
    type NotchSnapshot,
    type NotifPayload,
    type PluginManifest,
    type PluginPillState,
    type RightTabId,
    type SystemStats,
    type SystemThemePalette,
    type UserSettings,
    type WatchEvent,
    type WorkspaceInfo,
    type CliOsdPayload,
    type CliProgressPayload,
  } from "./lib/ipc";
  import { ICON_PATHS, type IconName } from "./lib/icons/paths";
  import { t, type I18nKey } from "./lib/i18n";
  import Icon from "./lib/components/Icon.svelte";
  import GarudaLogo from "./lib/components/GarudaLogo.svelte";
  import NotchShape from "./lib/components/NotchShape.svelte";
  import CalendarCard from "./lib/components/CalendarCard.svelte";
  import SystemTab from "./lib/components/SystemTab.svelte";
  import ActionsTab from "./lib/components/ActionsTab.svelte";
  import PrivacyTab from "./lib/components/PrivacyTab.svelte";
  import NotificationsPage, { type NotifItem } from "./lib/components/NotificationsPage.svelte";
  import ContextMenu from "./lib/components/ContextMenu.svelte";
  import SettingsModal from "./lib/components/SettingsModal.svelte";
  import TimerPopover from "./lib/components/TimerPopover.svelte";
  import ShelfTab, { type ShelfItem } from "./lib/components/ShelfTab.svelte";
  import ToolsTab from "./lib/components/ToolsTab.svelte";
  import PowerPanel from "./lib/components/PowerPanel.svelte";
  import LauncherPanel, { type LauncherMode, type QuickActionId } from "./lib/components/LauncherPanel.svelte";
  import PluginTabView from "./lib/components/PluginTabView.svelte";

  const isSettingsWin = typeof window !== "undefined" && new URLSearchParams(window.location.search).get("window") === "settings";
  const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

  const RIGHT_TAB_KEY = "garuda-notch-right-tab-id";
  const VALID_RIGHT_TABS: RightTabId[] = ["system", "notif", "actions", "privacy", "shelf", "tools"];
  function loadRightTab(): RightTabId {
    if (typeof localStorage === "undefined") return "system";
    const raw = localStorage.getItem(RIGHT_TAB_KEY) as RightTabId | null;
    if (raw && (VALID_RIGHT_TABS.includes(raw) || raw.startsWith("plugin:"))) return raw;
    return "system";
  }

  let hovered = $state(false);
  let sysTabId = $state<RightTabId>(loadRightTab());

  const SETTINGS_KEY = "garuda-notch-settings";
  function loadLocalSettings(): UserSettings {
    if (typeof localStorage === "undefined") return { ...DEFAULT_SETTINGS };
    try {
      const raw = localStorage.getItem(SETTINGS_KEY);
      if (raw) {
        const parsed = JSON.parse(raw) as Partial<UserSettings>;
        return {
          ...DEFAULT_SETTINGS,
          ...parsed,
          pill_items: normalizePillItems(parsed.pill_items),
          left_tabs: normalizeLeftTabs(parsed.left_tabs),
          right_tabs: normalizeRightTabs(parsed.right_tabs),
          action_items: normalizeActionItems(parsed.action_items),
          launcher_modes: normalizeLauncherModes(parsed.launcher_modes),
        };
      }
    } catch {}
    return { ...DEFAULT_SETTINGS };
  }

  let userSettings = $state<UserSettings>(loadLocalSettings());
  let installedPlugins = $state<PluginManifest[]>([]);
  const tr = (key: I18nKey) => t(userSettings.language, key);
  const pillItems = $derived(normalizePillItems(userSettings.pill_items, installedPlugins));
  const visibleRightTabs = $derived.by(() => {
    const list = normalizeRightTabs(userSettings.right_tabs, installedPlugins).filter((t) => t.visible);
    return list.length > 0 ? list : [{ id: "system" as RightTabId, visible: true }];
  });
  const enabledLauncherModes = $derived.by(() => {
    const list = normalizeLauncherModes(userSettings.launcher_modes)
      .filter((m) => m.visible)
      .map((m) => m.id);
    return list.length > 0 ? list : (["apps"] as LauncherMode[]);
  });
  const sysTabIdx = $derived(Math.max(0, visibleRightTabs.findIndex((t) => t.id === sysTabId)));

  $effect(() => {
    if (!visibleRightTabs.some((t) => t.id === sysTabId)) {
      sysTabId = visibleRightTabs[0].id;
      return;
    }
    if (typeof localStorage !== "undefined") {
      localStorage.setItem(RIGHT_TAB_KEY, sysTabId);
    }
  });
  const notchStyle = $derived(userSettings.notch_style);
  const dnd = $derived(userSettings.dnd);
  const osdBarWidth = $derived(Math.max(80, Math.min(340, userSettings.osd_bar_width || 180)));
  const compactMinWidth = $derived(
    userSettings.notch_scale === "compact" ? 96 : userSettings.notch_scale === "wide" ? 142 : 112,
  );
  let dropActive = $state(false);
  let bannerText = $state("");
  let bannerKind = $state<"volume" | "brightness" | "other">("other");
  let bannerHovering = $state(false);
  let osdScrubbing = $state(false);
  let bannerIcon = $state<IconName>("clip");
  let bannerColor = $state("#a6e3a1");
  let bannerValue = $state<number | null>(null);
  let bannerGradient = $state("");
  let bannerImage = $state("");
  let bannerWorkspaces = $state<WorkspaceInfo[] | null>(null);
  let bannerActionPath = $state("");
  let powerOpen = $state(false);
  let timerOpen = $state(false);
  let launcherOpen = $state(false);
  let launcherMode = $state<LauncherMode>("apps");
  let timerRunning = $state(false);
  let pomoPhase = $state<"focus" | "break" | null>(null);
  let pomoAutoDnd = $state(true);
  let dndBeforePomo = false;
  let confirmPower = $state<"reboot" | "poweroff" | null>(null);
  let ctxMenu = $state<{ x: number; y: number } | null>(null);
  let settingsOpen = $state(false);
  let timeStr = $state("");
  let dateStr = $state("");
  let leaveTimer: ReturnType<typeof setTimeout> | undefined;
  let enterTimer: ReturnType<typeof setTimeout> | undefined;
  let bannerTimer: ReturnType<typeof setTimeout> | undefined;
  let lastSwipe = 0;
  let compactWheelAccum = 0;

  let stats = $state<SystemStats>({
    cpu_percent: 4, cpu_temp: 54, cpu_name: "Ryzen 7 5800H",
    ram_used_gb: 7.1, ram_total_gb: 15, ram_percent: 47,
    disk_used_gb: 403, disk_total_gb: 453, disk_percent: 89,
    net_speed: "", battery_percent: 82, battery_status: "Discharging",
    os_name: "linux",
  });

  let volume = $state(64);
  let muted = $state(false);
  let brightness = $state(65);
  let wifiSsid = $state("Connected");
  let btOn = $state(true);
  let btDevice = $state("");
  let powerProfile = $state<"balanced" | "performance" | "power-saver">("balanced");
  let caffeine = $state(false);
  let darkMode = $state(true);
  let mediaTitle = $state("No media playing");
  let mediaArtist = $state("MPRIS / Media");
  let mediaArt = $state("");
  let mediaArtGlow = $state("");
  let mediaPlaying = $state(false);
  let mediaProgress = $state(0);
  let micApps = $state<string[]>([]);
  let camApps = $state<string[]>([]);
  let screenShareApps = $state<string[]>([]);
  let scratchpadCount = $state(0);
  let timerSeconds = $state(0);
  let timerTotalSeconds = $state(0);
  let timerSoundEnabled = $state(
    (() => {
      try {
        return localStorage.getItem("garuda-notch-timer-sound") !== "0";
      } catch {
        return true;
      }
    })(),
  );
  let sysTheme = $state<SystemThemePalette>({ source: "Default", primary: "#89b4fa", secondary: "#cba6f7", surface: "#111217" });
  const activeAccent = $derived(
    userSettings.accent_sync !== false
      ? sysTheme.primary || "#89b4fa"
      : userSettings.accent_color || "#89b4fa",
  );
  const timerProgressPct = $derived(
    timerTotalSeconds > 0 && timerSeconds > 0
      ? Math.min(100, Math.max(0, ((timerTotalSeconds - timerSeconds) / timerTotalSeconds) * 100))
      : 0,
  );

  function hexToRgbTuple(hex: string): string {
    const clean = hex.replace("#", "").trim();
    const full = clean.length === 3 ? clean.split("").map((c) => c + c).join("") : clean;
    if (full.length !== 6) return "137, 180, 250";
    const n = parseInt(full, 16);
    if (!Number.isFinite(n)) return "137, 180, 250";
    return `${(n >> 16) & 255}, ${(n >> 8) & 255}, ${n & 255}`;
  }

  $effect(() => {
    const hex = activeAccent;
    document.documentElement.style.setProperty("--accent", hex);
    document.documentElement.style.setProperty("--accent-rgb", hexToRgbTuple(hex));
  });

  function playTimerChime() {
    if (!timerSoundEnabled) return;
    try {
      const Ctx = window.AudioContext || (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
      if (!Ctx) return;
      const ctx = new Ctx();
      const now = ctx.currentTime;
      [1046.5, 1318.5].forEach((freq, idx) => {
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        osc.type = "sine";
        osc.frequency.setValueAtTime(freq, now + idx * 0.16);
        gain.gain.setValueAtTime(0.001, now + idx * 0.16);
        gain.gain.exponentialRampToValueAtTime(0.18, now + idx * 0.16 + 0.02);
        gain.gain.exponentialRampToValueAtTime(0.001, now + idx * 0.16 + 0.45);
        osc.connect(gain);
        gain.connect(ctx.destination);
        osc.start(now + idx * 0.16);
        osc.stop(now + idx * 0.16 + 0.48);
      });
      setTimeout(() => void ctx.close().catch(() => {}), 900);
    } catch {}
  }

  function toggleTimerSound() {
    timerSoundEnabled = !timerSoundEnabled;
    try {
      localStorage.setItem("garuda-notch-timer-sound", timerSoundEnabled ? "1" : "0");
    } catch {}
    if (timerSoundEnabled) playTimerChime();
  }
  let notifications = $state<NotifItem[]>([]);
  let agendaItems = $state<AgendaItem[]>([]);
  let shelfItems = $state<ShelfItem[]>([]);
  let pluginPills = $state<PluginPillState[]>([]);
  const firedReminders = new Set<string>();

  function resolveIcon(name: string, fallback: IconName = "bell"): IconName {
    if (name && Object.prototype.hasOwnProperty.call(ICON_PATHS, name)) {
      return name as IconName;
    }
    return fallback;
  }

  async function refreshPluginPills() {
    if (!inTauri) return;
    const res = await safeInvoke<PluginPillState[]>("poll_pill_plugins");
    if (res) pluginPills = res;
  }

  async function refreshPluginsList() {
    if (!inTauri) return;
    const list = await safeInvoke<PluginManifest[]>("list_plugins");
    if (list) installedPlugins = list;
  }
  let dropCooldownUntil = 0;
  let mediaInit = false;
  let prevTrackKey = "";
  let prevMediaPlaying = false;
  let privacyInit = false;
  let prevCamCount = 0;
  let prevMicCount = 0;

  $effect(() => {
    const src = mediaArt;
    if (!src) {
      mediaArtGlow = "";
      return;
    }
    let cancelled = false;
    const img = new Image();
    img.crossOrigin = "anonymous";
    img.onload = () => {
      if (cancelled) return;
      try {
        const c = document.createElement("canvas");
        c.width = 12;
        c.height = 12;
        const ctx = c.getContext("2d");
        if (!ctx) return;
        ctx.drawImage(img, 0, 0, 12, 12);
        const data = ctx.getImageData(0, 0, 12, 12).data;
        let bestR = 245, bestG = 194, bestB = 231, bestScore = -1;
        let sumR = 0, sumG = 0, sumB = 0, cnt = 0;
        for (let i = 0; i < data.length; i += 4) {
          if (data[i + 3] < 128) continue;
          const r = data[i], g = data[i + 1], b = data[i + 2];
          sumR += r; sumG += g; sumB += b; cnt++;
          const max = Math.max(r, g, b);
          const min = Math.min(r, g, b);
          const sat = max === 0 ? 0 : (max - min) / max;
          const lum = (max + min) / 510;
          if (lum < 0.14 || lum > 0.9) continue;
          const score = sat * 2.2 + (1 - Math.abs(lum - 0.55));
          if (score > bestScore) {
            bestScore = score;
            bestR = r; bestG = g; bestB = b;
          }
        }
        if (bestScore < 0 && cnt > 0) {
          bestR = Math.round(sumR / cnt);
          bestG = Math.round(sumG / cnt);
          bestB = Math.round(sumB / cnt);
        }
        const toHex = (n: number) => Math.max(40, Math.min(245, n)).toString(16).padStart(2, "0");
        mediaArtGlow = `#${toHex(bestR)}${toHex(bestG)}${toHex(bestB)}`;
      } catch {
        mediaArtGlow = "";
      }
    };
    img.onerror = () => { if (!cancelled) mediaArtGlow = ""; };
    img.src = src;
    return () => { cancelled = true; };
  });

  const fillColor = $derived(notchStyle === "black" ? "#000000" : "#141314");
  const notchGlowColor = $derived(
    pomoPhase === "focus"
      ? "#cba6f7"
      : pomoPhase === "break"
        ? "#a6e3a1"
        : bannerKind === "brightness"
          ? "#f9e2af"
          : bannerKind === "volume"
            ? "#f5c2e7"
            : mediaPlaying
              ? mediaArtGlow || "#f5c2e7"
              : stats.battery_status === "Charging"
                ? "#a6e3a1"
                : hovered || launcherOpen
                  ? activeAccent
                  : "",
  );
  const strokeColor = $derived(
    dropActive
      ? "rgba(137, 180, 250, 0.65)"
      : notchStyle === "black" ? "transparent" : "rgba(199, 197, 211, 0.22)",
  );
  const timerText = $derived.by(() => {
    const m = Math.floor(timerSeconds / 60);
    const s = timerSeconds % 60;
    return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  });

  let osdInit = false;
  let osdBusy = false;
  let prevCaps = false;
  let prevLayout = "";
  let activeWorkspace = $state(0);
  let statsInit = false;
  let prevBatStatus = "";
  let prevBatPercent = 100;
  let prevBtDevice = "";

  function scheduleBannerHide(ms = 1800) {
    if (bannerTimer) clearTimeout(bannerTimer);
    bannerTimer = setTimeout(() => {
      if (bannerHovering || osdScrubbing) return;
      bannerText = "";
      bannerKind = "other";
      bannerValue = null;
      bannerImage = "";
      bannerWorkspaces = null;
      bannerActionPath = "";
      if (!hovered && inTauri) void safeInvoke("set_compact_input_width", { width: 280 });
    }, ms);
  }

  function showBanner(
    msg: string,
    ms = 2200,
    icon: IconName = "clip",
    color = "#a6e3a1",
    value: number | null = null,
    gradient = "",
    image = "",
    actionPath = "",
    kind: "volume" | "brightness" | "other" = "other",
  ) {
    bannerWorkspaces = null;
    bannerText = msg;
    bannerKind = kind;
    bannerIcon = icon;
    bannerColor = color;
    bannerValue = value;
    bannerGradient = gradient;
    bannerImage = image;
    bannerActionPath = actionPath;
    if (!hovered && inTauri && (kind === "volume" || kind === "brightness")) {
      void safeInvoke("set_compact_input_width", { width: Math.max(280, osdBarWidth + 140) });
    }
    scheduleBannerHide(ms);
  }

  function scrubOsdFromClientX(el: HTMLElement, clientX: number) {
    const rect = el.getBoundingClientRect();
    if (rect.width <= 0) return;
    const pct = Math.round(Math.max(0, Math.min(1, (clientX - rect.left) / rect.width)) * 100);
    dropCooldownUntil = Date.now() + 1000;
    if (bannerKind === "brightness") {
      const clamped = Math.max(5, pct);
      if (clamped !== brightness) {
        brightness = clamped;
        void safeInvoke("set_brightness", { brightness: clamped });
      }
      bannerValue = clamped;
      bannerText = `${clamped}%`;
      bannerIcon = "brightness";
    } else if (bannerKind === "volume") {
      if (pct !== volume || muted) {
        volume = pct;
        muted = false;
        void safeInvoke("set_volume", { volume: pct });
      }
      bannerValue = pct;
      bannerText = `${pct}%`;
      bannerIcon = pct === 0 ? "muted" : "volume";
    }
  }

  function showWorkspaceBanner(list: WorkspaceInfo[], activeIdx: number) {
    bannerWorkspaces = list.length > 0 ? list : [{ idx: activeIdx, name: "", is_focused: true }];
    bannerText = `WS ${activeIdx}`;
    bannerValue = null;
    bannerImage = "";
    bannerActionPath = "";
    if (bannerTimer) clearTimeout(bannerTimer);
    bannerTimer = setTimeout(() => {
      bannerWorkspaces = null;
      bannerText = "";
    }, 1500);
  }

  async function pollFastOsd() {
    if (osdBusy) return;
    osdBusy = true;
    try {
      const osd = await safeInvoke<FastOsdState>("get_fast_osd_state");
      if (!osd) return;
      if (!osdInit) {
        volume = osd.volume;
        muted = osd.muted;
        brightness = osd.brightness;
        prevCaps = osd.caps_lock;
        prevLayout = osd.keyboard_layout;
        activeWorkspace = osd.active_workspace;
        osdInit = true;
        return;
      }
      if (osd.muted !== muted || osd.volume !== volume) {
        muted = osd.muted;
        volume = osd.volume;
        if (!hovered && !osdScrubbing) {
          showBanner(
            osd.muted ? "Muted" : `${osd.volume}%`,
            userSettings.osd_duration_ms || 1800,
            osd.muted ? "muted" : "volume",
            "#f5c2e7",
            osd.muted ? 0 : osd.volume,
            "linear-gradient(90deg, #f5c2e7, #cba6f7)",
            "",
            "",
            "volume",
          );
        }
      } else if (osd.brightness !== brightness) {
        brightness = osd.brightness;
        if (!hovered && !osdScrubbing) {
          showBanner(
            `${osd.brightness}%`,
            userSettings.osd_duration_ms || 1800,
            "brightness",
            "#f9e2af",
            osd.brightness,
            "linear-gradient(90deg, #f9e2af, #fab387)",
            "",
            "",
            "brightness",
          );
        }
      } else if (osd.active_workspace !== 0 && osd.active_workspace !== activeWorkspace) {
        activeWorkspace = osd.active_workspace;
        if (!hovered && userSettings.workspace_osd) showWorkspaceBanner(osd.workspaces, osd.active_workspace);
      } else if (osd.caps_lock !== prevCaps) {
        prevCaps = osd.caps_lock;
        if (!hovered) showBanner(osd.caps_lock ? "CAPS ON" : "CAPS OFF", 1400, "privacy", osd.caps_lock ? "#f38ba8" : "#a6e3a1");
      } else if (osd.keyboard_layout && osd.keyboard_layout !== prevLayout) {
        prevLayout = osd.keyboard_layout;
        if (!hovered) showBanner(osd.keyboard_layout, 1400, "actions", "#89b4fa");
      }
    } finally {
      osdBusy = false;
    }
  }

  function updateClock() {
    const now = new Date();
    const tz = userSettings.clock_timezone && userSettings.clock_timezone !== "local"
      ? userSettings.clock_timezone
      : undefined;
    timeStr = now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false, timeZone: tz });
    dateStr = now.toLocaleDateString("en-US", { weekday: "long", month: "short", day: "numeric", timeZone: tz });
  }

  function updateSettings(next: UserSettings) {
    const normalized: UserSettings = {
      ...DEFAULT_SETTINGS,
      ...next,
      pill_items: normalizePillItems(next.pill_items),
      left_tabs: normalizeLeftTabs(next.left_tabs),
      right_tabs: normalizeRightTabs(next.right_tabs),
      action_items: normalizeActionItems(next.action_items),
      launcher_modes: normalizeLauncherModes(next.launcher_modes),
    };
    userSettings = normalized;
    if (typeof localStorage !== "undefined") {
      try {
        localStorage.setItem(SETTINGS_KEY, JSON.stringify(normalized));
      } catch {}
    }
    updateClock();
    void safeInvoke("save_settings", { settings: normalized });
  }

  async function syncLocationByGps() {
    if (!userSettings.auto_location_sync || typeof navigator === "undefined" || !navigator.geolocation) return;
    navigator.geolocation.getCurrentPosition(
      async (pos) => {
        const lat = Number(pos.coords.latitude.toFixed(4));
        const lon = Number(pos.coords.longitude.toFixed(4));
        let city = `${lat}, ${lon}`;
        let tz = userSettings.clock_timezone;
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
        patchSettings({ weather_city: city, weather_lat: lat, weather_lon: lon, clock_timezone: tz });
      },
      () => {},
      { timeout: 6000 },
    );
  }

  function patchSettings(partial: Partial<UserSettings>) {
    updateSettings({ ...userSettings, ...partial });
  }

  function openSettings() {
    if (inTauri) {
      void setExpanded(false);
      void safeInvoke("open_settings_window");
    } else {
      settingsOpen = true;
      void setExpanded(false);
    }
  }

  async function cyclePower() {
    const order: Array<"balanced" | "performance" | "power-saver"> = ["balanced", "performance", "power-saver"];
    const fallback = order[(order.indexOf(powerProfile) + 1) % order.length];
    const next = await safeInvoke<"balanced" | "performance" | "power-saver">("cycle_power_profile", { current: powerProfile });
    powerProfile = next ?? fallback;
  }

  async function refreshStats() {
    const snap = await safeInvoke<NotchSnapshot>("get_notch_snapshot");
    if (!snap) return;
    stats = snap.stats;
    volume = snap.audio.volume;
    muted = snap.audio.muted;
    brightness = snap.audio.brightness;
    wifiSsid = snap.connectivity.wifi_ssid;
    btOn = snap.connectivity.bt_on;
    btDevice = snap.connectivity.bt_device;
    powerProfile = snap.connectivity.power_profile;
    darkMode = snap.connectivity.dark_mode;
    mediaTitle = snap.media.title;
    mediaArtist = snap.media.artist;
    mediaArt = snap.media.art_url;
    mediaPlaying = snap.media.playing;
    mediaProgress = snap.media.progress;
    const nextMic = snap.privacy.mic_apps;
    const nextCam = snap.privacy.cam_apps;
    if (privacyInit && !hovered && userSettings.privacy_osd) {
      if (nextCam.length > prevCamCount && nextCam[0]) {
        showBanner(`Camera: ${nextCam[0]}`, userSettings.osd_duration_ms, "cam", "#a6e3a1");
      } else if (nextMic.length > prevMicCount && nextMic[0]) {
        showBanner(`Mic: ${nextMic[0]}`, userSettings.osd_duration_ms, "mic", "#fab387");
      }
    }
    prevCamCount = nextCam.length;
    prevMicCount = nextMic.length;
    privacyInit = true;
    micApps = nextMic;
    camApps = nextCam;
    screenShareApps = snap.privacy.screen_share_apps ?? [];
    scratchpadCount = snap.privacy.scratchpad_count ?? 0;
    caffeine = snap.caffeine;

    const trackKey = `${snap.media.title}|${snap.media.artist}`;
    if (!mediaInit) {
      prevTrackKey = trackKey;
      prevMediaPlaying = snap.media.playing;
      mediaInit = true;
      return;
    }
    const trackChanged = snap.media.has_player && snap.media.playing && (trackKey !== prevTrackKey || !prevMediaPlaying);
    prevTrackKey = trackKey;
    prevMediaPlaying = snap.media.playing;

    if (!statsInit) {
      prevBatStatus = snap.stats.battery_status;
      prevBatPercent = snap.stats.battery_percent;
      prevBtDevice = snap.connectivity.bt_device;
      statsInit = true;
    } else if (!hovered) {
      if (userSettings.battery_osd && snap.stats.battery_status !== prevBatStatus) {
        if (snap.stats.battery_status === "Charging") {
          showBanner(`Charging ${snap.stats.battery_percent}%`, 2200, "battery", "#a6e3a1");
        } else if (snap.stats.battery_status === "Discharging") {
          showBanner(`Unplugged (${snap.stats.battery_percent}%)`, 2000, "battery", "#fab387");
        }
      } else if (
        userSettings.battery_osd &&
        snap.stats.battery_status !== "Charging" &&
        ((prevBatPercent > 20 && snap.stats.battery_percent <= 20) ||
          (prevBatPercent > 10 && snap.stats.battery_percent <= 10))
      ) {
        showBanner(`Low Battery ${snap.stats.battery_percent}%`, 3000, "battery", "#f38ba8");
      } else if (userSettings.bt_osd && snap.connectivity.bt_device !== prevBtDevice) {
        if (snap.connectivity.bt_device) {
          showBanner(`${snap.connectivity.bt_device} Connected`, 2200, "bluetooth", "#74c7ec");
        } else if (prevBtDevice) {
          showBanner(`${prevBtDevice} Disconnected`, 2000, "bluetooth", "#9e9689");
        }
      }
      prevBatStatus = snap.stats.battery_status;
      prevBatPercent = snap.stats.battery_percent;
      prevBtDevice = snap.connectivity.bt_device;
    } else {
      prevBatStatus = snap.stats.battery_status;
      prevBatPercent = snap.stats.battery_percent;
      prevBtDevice = snap.connectivity.bt_device;
    }

    if (inTauri && userSettings.watcher_osd) {
      const watchEvents = await safeInvoke<WatchEvent[]>("poll_watch_events");
      if (watchEvents && watchEvents.length > 0) {
        for (const ev of watchEvents) {
          if (ev.kind !== "download") continue;
          if (/^shelf-text-.*\.txt$/i.test(ev.title)) continue;
          if (/\.(png|jpe?g|webp|gif|avif|bmp|svg)$/i.test(ev.path)) {
            const thumb = (await safeInvoke<string>("read_image_data_url", { path: ev.path })) ?? "";
            stashShelf("image", ev.title, ev.path, undefined, thumb || undefined);
          } else {
            stashShelf("file", ev.title, ev.path);
          }
        }
        if (!hovered) {
          const first = watchEvents[0];
          if (first.kind === "download") {
            showBanner(`Saved: ${first.title}`, 2800, "download", "#94e2d5", null, "", "", first.path);
          } else {
            showBanner(`Drive: ${first.title}`, 2800, "usb", "#fab387", null, "", "", first.path);
          }
        }
      }
    }

    if (trackChanged && !hovered && !dnd && userSettings.media_osd) {
      const label = snap.media.artist && snap.media.artist !== "Unknown Artist"
        ? `${snap.media.title} — ${snap.media.artist}`
        : snap.media.title;
      showBanner(label, userSettings.osd_duration_ms, "media", "#fab387", null, "", snap.media.art_url);
    }
  }

  async function runLauncherQuickAction(action: QuickActionId) {
    launcherOpen = false;
    if (action === "lock" || action === "sleep" || action === "reboot" || action === "poweroff") {
      await setExpanded(false);
      await new Promise((r) => setTimeout(r, 40));
      const mapped = action === "sleep" ? "suspend" : action;
      await safeInvoke("power_action", { action: mapped });
      return;
    }
    if (action === "dnd") {
      patchSettings({ dnd: !dnd });
      await setExpanded(false);
      showBanner(!dnd ? "DND Enabled" : "DND Disabled", 1600, "moon", "#cba6f7");
      return;
    }
    if (action === "caffeine") {
      const next = await safeInvoke<boolean>("toggle_caffeine");
      caffeine = next ?? !caffeine;
      await setExpanded(false);
      showBanner(caffeine ? "Caffeine On" : "Caffeine Off", 1600, "caffeine", "#f9e2af");
      return;
    }
    if (action === "shot") {
      dropCooldownUntil = Date.now() + 1800;
      await setExpanded(false);
      await new Promise((r) => setTimeout(r, 190));
      await safeInvoke("take_screenshot");
      showBanner("Screenshot Saved!", 1800, "clip", "#94e2d5");
      return;
    }
    if (action === "settings") {
      openSettings();
      return;
    }
    if (action === "tools") {
      sysTabId = "tools";
      return;
    }
    if (action === "mixer") {
      sysTabId = "system";
      setTimeout(() => window.dispatchEvent(new CustomEvent("garuda-notch:open-subview", { detail: "mixer" })), 30);
      return;
    }
    if (action === "clip") {
      sysTabId = "actions";
      setTimeout(() => window.dispatchEvent(new CustomEvent("garuda-notch:open-subview", { detail: "clip" })), 30);
      return;
    }
  }

  let statsTick = 0;
  function handleIdleStatsTick() {
    if (document.hidden) return;
    statsTick++;
    if (hovered || statsTick % 3 === 0) {
      void refreshStats();
    }
  }

  async function setExpanded(next: boolean, exclusive = false) {
    if (hovered === next && !exclusive) return;
    hovered = next;
    bannerHovering = false;
    osdScrubbing = false;
    if (next) void refreshStats();
    if (!next) {
      powerOpen = false;
      timerOpen = false;
      launcherOpen = false;
      confirmPower = null;
    }
    try {
      await invoke("set_notch_expanded", { expanded: next, exclusive });
    } catch {}
  }

  async function runPowerAction(action: "lock" | "suspend" | "reboot" | "poweroff") {
    if ((action === "reboot" || action === "poweroff") && confirmPower !== action) {
      confirmPower = action;
      return;
    }
    confirmPower = null;
    powerOpen = false;
    await setExpanded(false);
    await safeInvoke("power_action", { action });
  }

  function openCtxMenu(e: MouseEvent) {
    e.preventDefault();
    if (enterTimer) clearTimeout(enterTimer);
    ctxMenu = { x: e.clientX, y: e.clientY };
    if (inTauri) void invoke("set_notch_expanded", { expanded: true }).catch(() => {});
  }

  function closeCtxMenu() {
    ctxMenu = null;
    if (!hovered && inTauri) void invoke("set_notch_expanded", { expanded: false }).catch(() => {});
  }

  function handleMouseEnter() {
    if (leaveTimer) clearTimeout(leaveTimer);
    if (enterTimer) clearTimeout(enterTimer);
    if (!dropActive && !bannerText && !ctxMenu && Date.now() > dropCooldownUntil) {
      enterTimer = setTimeout(() => {
        if (!dropActive && !bannerText && !ctxMenu && Date.now() > dropCooldownUntil) {
          void setExpanded(true);
        }
      }, userSettings.hover_delay_ms);
    }
  }

  function handleMouseLeave() {
    if (ctxMenu || launcherOpen) return;
    if (enterTimer) clearTimeout(enterTimer);
    if (leaveTimer) clearTimeout(leaveTimer);
    leaveTimer = setTimeout(() => void setExpanded(false), 150);
  }

  function forceCollapse() {
    if (enterTimer) clearTimeout(enterTimer);
    if (leaveTimer) clearTimeout(leaveTimer);
    if (ctxMenu) closeCtxMenu();
    void setExpanded(false);
  }

  function handleCompactAuxClick(e: MouseEvent) {
    if (e.button !== 1 || hovered || !userSettings.gesture_middle) return;
    e.preventDefault();
    if (enterTimer) clearTimeout(enterTimer);
    dropCooldownUntil = Date.now() + 1200;
    mediaPlaying = !mediaPlaying;
    void safeInvoke("media_action", { action: "play-pause" });
    showBanner(mediaPlaying ? "Playing" : "Paused", 1200, "media", "#f5c2e7", null, "", mediaArt);
  }

  function handleCompactWheel(e: WheelEvent) {
    if (hovered || !userSettings.gesture_wheel) return;
    e.preventDefault();
    if (enterTimer) clearTimeout(enterTimer);
    dropCooldownUntil = Date.now() + 950;
    const isHoriz = Math.abs(e.deltaX) > Math.abs(e.deltaY) || e.shiftKey;
    if (isHoriz) {
      const now = Date.now();
      if (now - lastSwipe < 260) return;
      lastSwipe = now;
      const d = e.shiftKey ? e.deltaY : e.deltaX;
      void safeInvoke("media_action", { action: d > 0 ? "next" : "prev" });
      showBanner(d > 0 ? "Next Track" : "Previous Track", 1100, "media", "#fab387");
      return;
    }
    const raw = -e.deltaY;
    compactWheelAccum += e.deltaMode === 1 ? raw * 24 : raw;
    if (Math.abs(compactWheelAccum) < 22) return;
    const steps = Math.max(-3, Math.min(3, Math.trunc(compactWheelAccum / 22)));
    compactWheelAccum -= steps * 22;
    if (bannerKind === "brightness") {
      const nextBri = Math.max(5, Math.min(100, brightness + steps * 5));
      if (nextBri !== brightness) {
        brightness = nextBri;
        void safeInvoke("set_brightness", { brightness: nextBri });
      }
      showBanner(`${brightness}%`, userSettings.osd_duration_ms || 1800, "brightness", "#f9e2af", brightness, "linear-gradient(90deg, #f9e2af, #fab387)", "", "", "brightness");
      return;
    }
    const nextVol = Math.max(0, Math.min(100, volume + steps * 2));
    if (nextVol !== volume) {
      volume = nextVol;
      muted = false;
      void safeInvoke("set_volume", { volume: nextVol });
    }
    showBanner(`${volume}%`, userSettings.osd_duration_ms || 1800, "volume", "#f5c2e7", volume, "linear-gradient(90deg, #f5c2e7, #cba6f7)", "", "", "volume");
  }

  function openJump(tab: RightTabId = "system") {
    if (enterTimer) clearTimeout(enterTimer);
    bannerText = "";
    if (visibleRightTabs.some((t) => t.id === tab)) sysTabId = tab;
    void setExpanded(true);
  }

  function checkAgendaReminders() {
    const now = new Date();
    const todayKey = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}-${String(now.getDate()).padStart(2, "0")}`;
    for (const item of agendaItems) {
      if (item.done || item.date !== todayKey || item.time !== timeStr) continue;
      const rKey = `${item.id}@${item.date}@${item.time}`;
      if (firedReminders.has(rKey)) continue;
      firedReminders.add(rKey);
      handleIncomingNotif({
        id: Date.now(),
        app: "Agenda",
        icon: "",
        summary: item.title,
        body: `Scheduled for ${item.time}`,
      });
    }
  }

  function handleTabsWheel(e: WheelEvent) {
    const d = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    if (Math.abs(d) < 10) return;
    e.preventDefault();
    e.stopPropagation();
    const now = Date.now();
    if (now - lastSwipe < 220) return;
    lastSwipe = now;
    const total = visibleRightTabs.length;
    sysTabId = visibleRightTabs[(sysTabIdx + (d > 0 ? 1 : -1) + total) % total].id;
  }

  function handleRightWheel(e: WheelEvent) {
    const isHoriz = Math.abs(e.deltaX) > Math.abs(e.deltaY) || e.shiftKey;
    if (!isHoriz) return;
    e.preventDefault();
    const now = Date.now();
    if (now - lastSwipe < 220) return;
    lastSwipe = now;
    const d = e.shiftKey ? e.deltaY : e.deltaX;
    const total = visibleRightTabs.length;
    sysTabId = visibleRightTabs[(sysTabIdx + (d > 0 ? 1 : -1) + total) % total].id;
  }

  function startTimer(mins: number, phase: "focus" | "break" | null = null) {
    if (phase === "focus" && pomoAutoDnd && !dnd) {
      dndBeforePomo = dnd;
      patchSettings({ dnd: true });
    } else if (phase !== "focus" && pomoPhase === "focus" && pomoAutoDnd && dnd !== dndBeforePomo) {
      patchSettings({ dnd: dndBeforePomo });
    }
    pomoPhase = phase;
    timerSeconds = mins * 60;
    timerTotalSeconds = mins * 60;
    timerRunning = true;
    timerOpen = false;
  }

  async function pickScreenColorGlobal(): Promise<string | null> {
    if (inTauri) {
      const hex = await safeInvoke<string>("pick_screen_color");
      if (typeof hex === "string" && hex.startsWith("#")) {
        const norm = hex.trim().toUpperCase();
        try {
          const raw = localStorage.getItem("garuda-notch-color-history");
          const prev = raw ? (JSON.parse(raw) as string[]) : [];
          const next = [norm, ...prev.filter((c) => c.toUpperCase() !== norm)].slice(0, 6);
          localStorage.setItem("garuda-notch-color-history", JSON.stringify(next));
        } catch {}
        await safeInvoke("copy_clipboard_text", { text: norm });
        showBanner(`${norm} Copied!`, 2400, "eyedropper", norm);
        return norm;
      }
      return null;
    }
    const EyeDropperCtor = (window as unknown as { EyeDropper?: new () => { open: () => Promise<{ sRGBHex: string }> } }).EyeDropper;
    if (EyeDropperCtor) {
      try {
        const res = await new EyeDropperCtor().open();
        return res?.sRGBHex?.toUpperCase() ?? null;
      } catch {
        return null;
      }
    }
    showBanner("Screen picker butuh desktop / Chromium", 1800, "eyedropper", "#f38ba8");
    return null;
  }

  function resetTimer() {
    if (pomoPhase === "focus" && pomoAutoDnd && dnd !== dndBeforePomo) {
      patchSettings({ dnd: dndBeforePomo });
    }
    pomoPhase = null;
    timerSeconds = 0;
    timerTotalSeconds = 0;
    timerRunning = false;
  }

  function persistShelf(next: ShelfItem[]) {
    shelfItems = next;
    void safeInvoke("save_shelf", { items: next });
  }

  function stashShelf(kind: ShelfItem["kind"], label: string, payload: string, mime?: string, thumb?: string) {
    const t = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
    const filtered = shelfItems.filter((s) => s.payload !== payload);
    persistShelf([{ id: Date.now(), kind, label, payload, mime, thumb, time: t }, ...filtered].slice(0, 12));
  }

  function fileToDataUrl(file: File): Promise<string> {
    return new Promise((resolve) => {
      const reader = new FileReader();
      reader.onload = () => resolve(typeof reader.result === "string" ? reader.result : "");
      reader.onerror = () => resolve("");
      reader.readAsDataURL(file);
    });
  }

  async function handleDrop(e: DragEvent) {
    e.preventDefault();
    dropActive = false;
    dropCooldownUntil = Date.now() + 2000;
    void setExpanded(false);
    const dt = e.dataTransfer;
    const droppedFile = dt?.files?.[0];
    const droppedText = dt?.getData("text/uri-list")?.trim() || dt?.getData("text/plain")?.trim() || "";
    const droppedHtml = dt?.getData("text/html") || "";
    const htmlImg = droppedHtml.match(/<img[^>]+src=["']([^"']+)["']/i)?.[1] ?? "";
    const dataUrlPromise = droppedFile?.type.startsWith("image/") ? fileToDataUrl(droppedFile) : null;
    // Extract DataTransfer payload synchronously before any await
    const label = await copyDroppedData(dt, (progress) => {
      showBanner(progress, 4000, "clip", "#89b4fa");
    });
    if (droppedFile) {
      if (droppedFile.type.startsWith("image/")) {
        const dataUrl = dataUrlPromise ? await dataUrlPromise : "";
        stashShelf("image", droppedFile.name, dataUrl || droppedFile.name, droppedFile.type, dataUrl || undefined);
      } else {
        stashShelf("file", droppedFile.name, droppedFile.name, droppedFile.type);
      }
    } else if (htmlImg || droppedText) {
      const imgUrl = htmlImg || droppedText;
      const looksLikeImg =
        label === "Image Copied!" ||
        !!htmlImg ||
        /^data:image\//i.test(imgUrl) ||
        /\.(png|jpe?g|webp|gif|svg|bmp)(\?.*)?$/i.test(imgUrl);
      if (looksLikeImg) {
        const cleanName = imgUrl.startsWith("data:")
          ? "Image"
          : decodeURIComponent(imgUrl.split("?")[0].split("/").pop() || "Image").slice(0, 32);
        stashShelf("image", cleanName, imgUrl, undefined, imgUrl);
      } else {
        stashShelf("text", droppedText.slice(0, 48), droppedText);
      }
    }
    dropCooldownUntil = Date.now() + 900;
    if (label) showBanner(label, 2400, "clip", "#a6e3a1");
  }

  function handleIncomingNotif(payload: NotifPayload) {
    const nowTime = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
    notifications = [
      { id: payload.id, app: payload.app, icon: payload.icon, summary: payload.summary, body: payload.body, time: nowTime },
      ...notifications,
    ].slice(0, 30);
    const appMuted = userSettings.muted_apps.some((a) => payload.app.toLowerCase().includes(a.toLowerCase()));
    if (!dnd && !appMuted && !hovered) {
      const preview = payload.summary
        ? payload.body ? `${payload.summary} · ${payload.body}` : payload.summary
        : payload.body;
      showBanner(preview || payload.app, userSettings.osd_duration_ms, "bell", "#f9e2af", null, "", payload.icon);
    }
  }

  const SAMPLE_ART =
    "data:image/svg+xml;utf8," +
    encodeURIComponent(
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#f38ba8"/><stop offset="50%" stop-color="#cba6f7"/><stop offset="100%" stop-color="#89b4fa"/></linearGradient></defs><rect width="120" height="120" fill="url(#g)"/><circle cx="60" cy="52" r="24" fill="rgba(17,17,27,0.35)"/><circle cx="60" cy="52" r="8" fill="#eae2d4"/><rect x="26" y="88" width="68" height="8" rx="4" fill="rgba(17,17,27,0.4)"/></svg>`,
    );

  function loadBrowserSamples() {
    const t = new Date();
    const todayKey = `${t.getFullYear()}-${String(t.getMonth() + 1).padStart(2, "0")}-${String(t.getDate()).padStart(2, "0")}`;
    stats = { ...stats, net_speed: "↓1.2M ↑240K" };
    wifiSsid = "Garuda-5G";
    btDevice = "WH-1000XM5";
    mediaTitle = "Save Your Tears (Remix)";
    mediaArtist = "The Weeknd, Ariana Grande";
    mediaArt = SAMPLE_ART;
    mediaPlaying = true;
    mediaProgress = 0.42;
    micApps = ["Discord"];
    camApps = ["OBS Studio"];
    screenShareApps = ["PipeWire Cast"];
    scratchpadCount = 1;
    notifications = [
      { id: 1, app: "Discord", summary: "UI/UX Thread", body: "Blur album art sudah mantap!", time: "13:05" },
      { id: 2, app: "GitHub", summary: "garudabase/garuda-notch", body: "main pushed (881dddc)", time: "12:57" },
    ];
    if (agendaItems.length === 0) {
      agendaItems = [
        { id: 1, date: todayKey, time: "09:30", title: "Daily Standup", done: true, color: "#89b4fa" },
        { id: 2, date: todayKey, time: "14:00", title: "Notch UI Review", done: false, color: "#cba6f7" },
      ];
    }
    shelfItems = [
      { id: 1, kind: "image", label: "album-cover.svg", payload: SAMPLE_ART, mime: "image/svg+xml", time: "13:02" },
      { id: 2, kind: "text", label: "github.com/garudabase/garuda-notch", payload: "https://github.com/garudabase/garuda-notch", time: "12:55" },
      { id: 3, kind: "file", label: "notes-backup.txt", payload: "/home/supardi/.config/garuda-notch/notes.txt", time: "12:40" },
    ];
  }

  onMount(() => {
    void safeInvoke<UserSettings>("get_settings").then((saved) => {
      if (saved) {
        userSettings = {
          ...DEFAULT_SETTINGS,
          ...saved,
          pill_items: normalizePillItems(saved.pill_items),
          left_tabs: normalizeLeftTabs(saved.left_tabs),
          right_tabs: normalizeRightTabs(saved.right_tabs),
          action_items: normalizeActionItems(saved.action_items),
          launcher_modes: normalizeLauncherModes(saved.launcher_modes),
        };
      }
    });
    const unlistenSettings = inTauri
      ? listen<UserSettings>("notch://settings-updated", (ev) => {
          userSettings = {
            ...DEFAULT_SETTINGS,
            ...ev.payload,
            pill_items: normalizePillItems(ev.payload.pill_items),
            left_tabs: normalizeLeftTabs(ev.payload.left_tabs),
            right_tabs: normalizeRightTabs(ev.payload.right_tabs),
            action_items: normalizeActionItems(ev.payload.action_items),
            launcher_modes: normalizeLauncherModes(ev.payload.launcher_modes),
          };
        })
      : null;

    if (isSettingsWin) {
      return () => {
        if (unlistenSettings) void unlistenSettings.then((fn) => fn());
      };
    }

    updateClock();
    if (!inTauri) {
      loadBrowserSamples();
    } else {
      void safeInvoke<AgendaItem[]>("get_agenda").then((saved) => {
        if (saved) agendaItems = saved;
      });
      void safeInvoke<ShelfItem[]>("get_shelf").then((saved) => {
        if (saved) shelfItems = saved;
      });
      void refreshStats();
    }
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        if (settingsOpen) { settingsOpen = false; return; }
        if (launcherOpen) { launcherOpen = false; forceCollapse(); return; }
        if (timerOpen) { timerOpen = false; return; }
        if (powerOpen) { powerOpen = false; confirmPower = null; return; }
        forceCollapse();
        return;
      }
      if (!hovered || timerOpen || powerOpen || settingsOpen || launcherOpen) return;
      const activeEl = document.activeElement as HTMLElement | null;
      const tag = activeEl?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;
      const inLeftTabs = !!activeEl?.closest(".cal-tabs");
      const inRightTabs = !!activeEl?.closest(".tabs");
      const inBodyFocus =
        !!activeEl &&
        activeEl !== document.body &&
        !inLeftTabs &&
        !inRightTabs;
      if (e.key >= "1" && e.key <= "6") {
        const idx = Number(e.key) - 1;
        if (visibleRightTabs[idx]) sysTabId = visibleRightTabs[idx].id;
      } else if ((e.altKey && e.key === "ArrowRight") || e.key === "]") {
        e.preventDefault();
        window.dispatchEvent(new CustomEvent("garuda-notch:left-tab-step", { detail: 1 }));
      } else if ((e.altKey && e.key === "ArrowLeft") || e.key === "[") {
        e.preventDefault();
        window.dispatchEvent(new CustomEvent("garuda-notch:left-tab-step", { detail: -1 }));
      } else if (!inBodyFocus && e.key === "ArrowRight") {
        e.preventDefault();
        if (inLeftTabs) {
          window.dispatchEvent(new CustomEvent("garuda-notch:left-tab-step", { detail: 1 }));
        } else {
          const total = visibleRightTabs.length;
          sysTabId = visibleRightTabs[(sysTabIdx + 1) % total].id;
        }
      } else if (!inBodyFocus && e.key === "ArrowLeft") {
        e.preventDefault();
        if (inLeftTabs) {
          window.dispatchEvent(new CustomEvent("garuda-notch:left-tab-step", { detail: -1 }));
        } else {
          const total = visibleRightTabs.length;
          sysTabId = visibleRightTabs[(sysTabIdx - 1 + total) % total].id;
        }
      } else if (e.code === "Space" && tag !== "BUTTON" && activeEl?.getAttribute("role") !== "button") {
        e.preventDefault();
        mediaPlaying = !mediaPlaying;
        void safeInvoke("media_action", { action: "play-pause" });
      }
    };
    const onVisibility = () => { if (document.hidden) forceCollapse(); };
    const onContextMenu = (e: MouseEvent) => e.preventDefault();
    const onBlockZoomWheel = (e: WheelEvent) => {
      if (e.ctrlKey || e.metaKey) e.preventDefault();
    };
    const onBlockZoomKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && ["+", "=", "-", "_", "0"].includes(e.key)) {
        e.preventDefault();
      }
    };
    const onBlockGesture = (e: Event) => e.preventDefault();
    const onWinError = (e: ErrorEvent) => {
      void safeInvoke("log_error", { source: "frontend", message: `${e.message} (${e.filename}:${e.lineno})` });
    };
    const onUnhandledRej = (e: PromiseRejectionEvent) => {
      void safeInvoke("log_error", { source: "promise", message: String(e.reason) });
    };
    document.addEventListener("mouseleave", handleMouseLeave);
    document.addEventListener("visibilitychange", onVisibility);
    document.addEventListener("contextmenu", onContextMenu);
    window.addEventListener("wheel", onBlockZoomWheel, { passive: false, capture: true });
    window.addEventListener("keydown", onBlockZoomKey, { passive: false, capture: true });
    window.addEventListener("gesturestart", onBlockGesture, { passive: false, capture: true });
    window.addEventListener("gesturechange", onBlockGesture, { passive: false, capture: true });
    window.addEventListener("error", onWinError);
    window.addEventListener("unhandledrejection", onUnhandledRej);
    window.addEventListener("blur", forceCollapse);
    window.addEventListener("keydown", onKeyDown);
    const unlistenLeave = inTauri ? listen("notch://pointer-left", () => handleMouseLeave()) : null;
    const unlistenNotif = inTauri ? listen<NotifPayload>("notch://notification", (ev) => handleIncomingNotif(ev.payload)) : null;
    const unlistenCliOsd = inTauri
      ? listen<CliOsdPayload>("notch://cli-osd", async (ev) => {
          const p = ev.payload;
          let imgUrl = "";
          if (p.image) {
            imgUrl = (await safeInvoke<string>("read_image_data_url", { path: p.image })) ?? "";
          }
          showBanner(
            p.text,
            p.duration || 2200,
            resolveIcon(p.icon, "bell"),
            p.color || "#a6e3a1",
            null,
            "",
            imgUrl,
            p.image || "",
          );
        })
      : null;
    const unlistenAddShelf = inTauri
      ? listen<{ path: string }>("notch://add-shelf", async (ev) => {
          const path = ev.payload?.path?.trim();
          if (!path) return;
          const label = path.split("/").pop() || path;
          const isImg = /\.(png|jpe?g|webp|gif|avif|bmp|svg)$/i.test(path);
          if (isImg) {
            const thumb = (await safeInvoke<string>("read_image_data_url", { path })) ?? "";
            stashShelf("image", label, path, undefined, thumb || undefined);
          } else {
            stashShelf("file", label, path);
          }
        })
      : null;
    const unlistenAddShelfText = inTauri
      ? listen<{ text: string }>("notch://add-shelf-text", (ev) => {
          const text = ev.payload?.text ?? "";
          if (!text.trim()) return;
          const label = text.trim().split(/\r?\n/)[0].slice(0, 40) || "Text";
          stashShelf("text", label, text);
        })
      : null;
    const unlistenCliProgress = inTauri
      ? listen<CliProgressPayload>("notch://cli-progress", (ev) => {
          const p = ev.payload;
          const pct = Math.max(0, Math.min(100, Math.round(p.progress)));
          const msg = p.label ? `${p.label} ${pct}%` : `${pct}%`;
          const col = p.color || "#89b4fa";
          showBanner(
            msg,
            p.duration || (pct >= 100 ? 1800 : 8000),
            resolveIcon(p.icon, "download"),
            col,
            pct,
            `linear-gradient(90deg, ${col}, #cba6f7)`,
          );
          if (!hovered) {
            void safeInvoke("set_compact_input_width", { width: Math.max(280, osdBarWidth + 220) });
          }
        })
      : null;
    const unlistenCliHideOsd = inTauri
      ? listen("notch://cli-hide-osd", () => {
          if (bannerTimer) clearTimeout(bannerTimer);
          bannerText = "";
          bannerKind = "other";
          bannerValue = null;
          bannerImage = "";
          bannerWorkspaces = null;
          bannerActionPath = "";
          if (!hovered) void safeInvoke("set_compact_input_width", { width: 280 });
        })
      : null;
    const unlistenPluginsReload = inTauri
      ? listen("notch://plugins-reload", () => {
          void refreshPluginsList();
          void refreshPluginPills();
        })
      : null;
    const unlistenToggle = inTauri
      ? listen("notch://toggle", () => {
          if (hovered && !launcherOpen) {
            forceCollapse();
          } else {
            if (enterTimer) clearTimeout(enterTimer);
            if (leaveTimer) clearTimeout(leaveTimer);
            launcherOpen = false;
            bannerText = "";
            void setExpanded(true, true);
          }
        })
      : null;
    const unlistenLauncher = inTauri
      ? listen("notch://launcher", () => {
          const modes = enabledLauncherModes;
          if (hovered && launcherOpen) {
            const idx = modes.indexOf(launcherMode);
            if (idx >= 0 && idx + 1 < modes.length) {
              launcherMode = modes[idx + 1];
            } else {
              forceCollapse();
            }
          } else {
            if (enterTimer) clearTimeout(enterTimer);
            if (leaveTimer) clearTimeout(leaveTimer);
            powerOpen = false;
            timerOpen = false;
            launcherMode = modes[0];
            launcherOpen = true;
            bannerText = "";
            void setExpanded(true, true);
          }
        })
      : null;
    const unlistenLauncherMode = inTauri
      ? listen<LauncherMode>("notch://launcher-mode", (ev) => {
          const target = ev.payload;
          if (hovered && launcherOpen && launcherMode === target) {
            forceCollapse();
          } else {
            if (enterTimer) clearTimeout(enterTimer);
            if (leaveTimer) clearTimeout(leaveTimer);
            powerOpen = false;
            timerOpen = false;
            launcherMode = target;
            launcherOpen = true;
            bannerText = "";
            void setExpanded(true, true);
          }
        })
      : null;
    let unlistenDrag: Promise<() => void> | null = null;
    if (inTauri) {
      try {
        unlistenDrag = getCurrentWebviewWindow().onDragDropEvent(async (ev) => {
          if (ev.payload.type === "enter" || ev.payload.type === "over") {
            dropActive = true;
            void setExpanded(false);
          } else if (ev.payload.type === "leave") {
            dropActive = false;
          } else if (ev.payload.type === "drop") {
            dropActive = false;
            dropCooldownUntil = Date.now() + 2000;
            void setExpanded(false);
            const firstPath = ev.payload.paths[0];
            if (firstPath) {
              showBanner("Copying...", 4000, "clip", "#89b4fa");
              const label = await safeInvoke<string>("copy_clipboard_path", { path: firstPath });
              const base = firstPath.split("/").pop() || firstPath;
              const isImg = label === "Image Copied!" || /\.(png|jpe?g|webp|gif|svg|bmp)$/i.test(firstPath);
              const thumb = isImg ? (await safeInvoke<string | null>("read_image_data_url", { path: firstPath })) ?? undefined : undefined;
              stashShelf(isImg ? "image" : "file", base, firstPath, undefined, thumb);
              dropCooldownUntil = Date.now() + 900;
              showBanner(label ?? "File Copied!", 2400, "clip", "#a6e3a1");
            }
          }
        });
      } catch {}
    }
    const cId = setInterval(() => {
      updateClock();
      checkAgendaReminders();
      if (timerRunning && timerSeconds > 0) {
        timerSeconds--;
        if (timerSeconds === 0) {
          timerRunning = false;
          timerTotalSeconds = 0;
          playTimerChime();
          const finishedPhase = pomoPhase;
          if (finishedPhase === "focus" && pomoAutoDnd && dnd !== dndBeforePomo) {
            patchSettings({ dnd: dndBeforePomo });
          }
          pomoPhase = null;
          handleIncomingNotif({
            id: Date.now(),
            app: finishedPhase ? "Pomodoro" : "Timer",
            icon: "",
            summary: finishedPhase === "focus"
              ? "Focus Complete!"
              : finishedPhase === "break"
                ? "Break Finished!"
                : "Timer Finished!",
            body: finishedPhase === "focus" ? "Time for a 5m break" : "Countdown completed",
          });
        }
      }
    }, 1000);
    const sId = setInterval(() => handleIdleStatsTick(), 2000);
    const pId = setInterval(() => {
      if (!document.hidden && !hovered) void refreshPluginPills();
    }, 2000);
    const oId = setInterval(() => {
      if (!document.hidden) void pollFastOsd();
    }, 450);
    const gId = setInterval(() => void syncLocationByGps(), 30 * 60 * 1000);
    const syncTheme = async () => {
      if (userSettings.accent_sync === false) return;
      const res = await safeInvoke<SystemThemePalette>("get_system_theme");
      if (res) sysTheme = res;
    };
    const tId = setInterval(() => void syncTheme(), 15_000);
    void pollFastOsd();
    void refreshPluginsList();
    void refreshPluginPills();
    void syncLocationByGps();
    void syncTheme();
    return () => {
      clearInterval(cId);
      clearInterval(sId);
      clearInterval(pId);
      clearInterval(oId);
      clearInterval(gId);
      clearInterval(tId);
      if (unlistenSettings) void unlistenSettings.then((fn) => fn());
      if (unlistenLeave) void unlistenLeave.then((fn) => fn());
      if (unlistenNotif) void unlistenNotif.then((fn) => fn());
      if (unlistenCliOsd) void unlistenCliOsd.then((fn) => fn());
      if (unlistenAddShelf) void unlistenAddShelf.then((fn) => fn());
      if (unlistenAddShelfText) void unlistenAddShelfText.then((fn) => fn());
      if (unlistenCliProgress) void unlistenCliProgress.then((fn) => fn());
      if (unlistenCliHideOsd) void unlistenCliHideOsd.then((fn) => fn());
      if (unlistenPluginsReload) void unlistenPluginsReload.then((fn) => fn());
      if (unlistenToggle) void unlistenToggle.then((fn) => fn());
      if (unlistenLauncher) void unlistenLauncher.then((fn) => fn());
      if (unlistenLauncherMode) void unlistenLauncherMode.then((fn) => fn());
      if (unlistenDrag) void unlistenDrag.then((fn) => fn());
      document.removeEventListener("mouseleave", handleMouseLeave);
      document.removeEventListener("visibilitychange", onVisibility);
      document.removeEventListener("contextmenu", onContextMenu);
      window.removeEventListener("wheel", onBlockZoomWheel, true);
      window.removeEventListener("keydown", onBlockZoomKey, true);
      window.removeEventListener("gesturestart", onBlockGesture, true);
      window.removeEventListener("gesturechange", onBlockGesture, true);
      window.removeEventListener("error", onWinError);
      window.removeEventListener("unhandledrejection", onUnhandledRej);
      window.removeEventListener("blur", forceCollapse);
      window.removeEventListener("keydown", onKeyDown);
    };
  });
</script>

{#if isSettingsWin}
  <SettingsModal
    settings={userSettings}
    standalone={true}
    onUpdate={updateSettings}
    onClose={() => { if (inTauri) void getCurrentWebviewWindow().close(); }}
  />
{:else}
<main class="stage">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    role="region"
    aria-label="GarudaNotch"
    onmouseenter={handleMouseEnter}
    onmouseleave={handleMouseLeave}
    onpointerleave={handleMouseLeave}
    onmousedown={handleCompactAuxClick}
    onwheel={handleCompactWheel}
    oncontextmenu={openCtxMenu}
    ondragover={(e) => { e.preventDefault(); dropActive = true; void setExpanded(false); }}
    ondragleave={() => (dropActive = false)}
    ondrop={handleDrop}
  >
    <NotchShape
      fill={fillColor}
      stroke={strokeColor}
      glow={notchGlowColor}
      bottomRadius={hovered ? 20 : 14}
      minWidth={compactMinWidth}
      animSpeed={userSettings.anim_speed}
      placement={userSettings.notch_placement}
    >
      {#if dropActive}
        <div class="compact-row"><Icon name="clip" size={12} color="#89b4fa" /> Drop to Copy</div>
      {:else if bannerWorkspaces}
        <div class="compact-row ws-row">
          {#each bannerWorkspaces as ws (ws.idx)}
            <button
              type="button"
              class="ws-dot"
              class:active={ws.idx === activeWorkspace}
              title={ws.name ? `Workspace ${ws.idx}: ${ws.name}` : `Workspace ${ws.idx}`}
              onclick={(e) => {
                e.stopPropagation();
                void safeInvoke("focus_niri_workspace", { idx: ws.idx });
              }}
            >
              {ws.idx}
            </button>
          {/each}
        </div>
      {:else if bannerText}
        {@const isOsdControl = bannerKind === "volume" || bannerKind === "brightness"}
        <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
        <div
          class="compact-row"
          class:clickable-osd={!!bannerActionPath}
          onmouseenter={() => {
            if (isOsdControl) {
              bannerHovering = true;
              if (bannerTimer) clearTimeout(bannerTimer);
            }
          }}
          onmouseleave={() => {
            if (bannerHovering) {
              bannerHovering = false;
              if (!osdScrubbing) scheduleBannerHide(1200);
            }
          }}
          onclick={() => { if (bannerActionPath) void safeInvoke("open_local_path", { path: bannerActionPath }); }}
        >
          {#if bannerImage}
            <img class="osd-img" src={bannerImage} alt="" />
          {:else if bannerKind === "volume"}
            <button
              type="button"
              class="osd-ico-btn"
              title={muted ? "Unmute" : "Mute"}
              onclick={(e) => {
                e.stopPropagation();
                muted = !muted;
                void safeInvoke("toggle_mute");
                bannerIcon = muted ? "muted" : "volume";
                bannerValue = muted ? 0 : volume;
                bannerText = muted ? "Muted" : `${volume}%`;
              }}
            >
              <Icon name={bannerIcon} size={13} color={bannerColor} />
            </button>
          {:else}
            <Icon name={bannerIcon} size={13} color={bannerColor} />
          {/if}
          {#if bannerValue !== null}
            {#if isOsdControl}
              <div
                class="osd-bar interactive"
                class:scrubbing={osdScrubbing}
                style:width={`${osdBarWidth}px`}
                role="slider"
                tabindex="0"
                aria-label={bannerKind === "brightness" ? "Brightness" : "Volume"}
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={bannerValue}
                onpointerdown={(e) => {
                  e.stopPropagation();
                  osdScrubbing = true;
                  if (bannerTimer) clearTimeout(bannerTimer);
                  e.currentTarget.setPointerCapture(e.pointerId);
                  scrubOsdFromClientX(e.currentTarget, e.clientX);
                }}
                onpointermove={(e) => {
                  if (!osdScrubbing) return;
                  scrubOsdFromClientX(e.currentTarget, e.clientX);
                }}
                onpointerup={(e) => {
                  if (!osdScrubbing) return;
                  osdScrubbing = false;
                  if (e.currentTarget.hasPointerCapture(e.pointerId)) {
                    e.currentTarget.releasePointerCapture(e.pointerId);
                  }
                  if (!bannerHovering) scheduleBannerHide(1200);
                }}
                onpointercancel={() => {
                  osdScrubbing = false;
                  if (!bannerHovering) scheduleBannerHide(1200);
                }}
              >
                <div class="osd-track">
                  <div class="osd-fill" style:width={`${bannerValue}%`} style:background={bannerGradient}></div>
                </div>
                <div
                  class="osd-thumb"
                  style:left={`${bannerValue}%`}
                  style:box-shadow={`0 0 10px ${bannerColor}`}
                ></div>
              </div>
            {:else}
              <div class="osd-bar" style:width={`${osdBarWidth}px`}>
                <div class="osd-fill" style:width={`${bannerValue}%`} style:background={bannerGradient}></div>
              </div>
            {/if}
          {/if}
          <span class="osd-text" class:osd-pct={bannerValue !== null}>{bannerText}</span>
        </div>
      {:else if !hovered}
        <div class="compact-row idle-pill">
          {#each pillItems as item (item.id)}
            {#if item.mode !== "off"}
              {#if item.id === "garuda"}
                <button type="button" class="pill-badge garuda-badge" title="GarudaNotch" onclick={() => openJump("system")}>
                  <GarudaLogo size={11} />
                </button>
              {:else if item.id === "clock"}
                <span>{timeStr}</span>
              {:else if item.id === "cpu"}
                {@const isHigh = stats.cpu_percent >= 80}
                {#if item.mode === "always" || isHigh}
                  <button
                    type="button"
                    class="pill-badge stat-pill cpu-pill"
                    class:high={isHigh}
                    title={`CPU ${stats.cpu_percent}%`}
                    onclick={() => openJump("system")}
                  >
                    <Icon name="cpu" size={10} />
                    <span>{stats.cpu_percent}%</span>
                  </button>
                {/if}
              {:else if item.id === "ram"}
                {@const isHigh = stats.ram_percent >= 80}
                {#if item.mode === "always" || isHigh}
                  <button
                    type="button"
                    class="pill-badge stat-pill ram-pill"
                    class:high={isHigh}
                    title={`RAM ${stats.ram_percent}%`}
                    onclick={() => openJump("system")}
                  >
                    <Icon name="ram" size={10} />
                    <span>{stats.ram_percent}%</span>
                  </button>
                {/if}
              {:else if item.id === "disk"}
                {@const isHigh = stats.disk_percent >= 85}
                {#if item.mode === "always" || isHigh}
                  <button
                    type="button"
                    class="pill-badge stat-pill disk-pill"
                    class:high={isHigh}
                    title={`Storage ${stats.disk_percent}%`}
                    onclick={() => openJump("system")}
                  >
                    <Icon name="storage" size={10} />
                    <span>{stats.disk_percent}%</span>
                  </button>
                {/if}
              {:else if item.id === "battery"}
                {@const isCharging = stats.battery_status === "Charging"}
                {@const isLow = stats.battery_percent <= 20 && !isCharging}
                {#if item.mode === "always" || isCharging || isLow}
                  <button
                    type="button"
                    class="pill-badge bat-badge"
                    class:charging={isCharging}
                    class:low={isLow}
                    title={`Battery ${stats.battery_percent}% (${stats.battery_status})`}
                    onclick={() => openJump("system")}
                  >
                    <Icon name="battery" size={10} />
                    <span>{stats.battery_percent}%</span>
                  </button>
                {/if}
              {:else if item.id === "privacy"}
                {#if camApps.length > 0}
                  <button type="button" class="pill-badge cam-badge" title={`Camera: ${camApps.join(", ")}`} onclick={() => openJump("privacy")}>
                    <Icon name="cam" size={10} />
                  </button>
                {/if}
                {#if micApps.length > 0}
                  <button type="button" class="pill-badge mic-badge" title={`Mic: ${micApps.join(", ")}`} onclick={() => openJump("privacy")}>
                    <Icon name="mic" size={10} />
                  </button>
                {/if}
                {#if screenShareApps.length > 0}
                  <button type="button" class="pill-badge share-badge" title={`Screen Share: ${screenShareApps.join(", ")}`} onclick={() => openJump("privacy")}>
                    <Icon name="screen" size={10} />
                  </button>
                {/if}
                {#if scratchpadCount > 0}
                  <button type="button" class="pill-badge scratch-badge" title={`Scratchpad: ${scratchpadCount} hidden`} onclick={() => openJump("privacy")}>
                    <Icon name="scratchpad" size={10} /> {scratchpadCount}
                  </button>
                {/if}
                {#if item.mode === "always" && camApps.length === 0 && micApps.length === 0 && screenShareApps.length === 0 && scratchpadCount === 0}
                  <button type="button" class="pill-badge idle-badge" title="Privacy Clear" onclick={() => openJump("privacy")}>
                    <Icon name="privacy" size={10} />
                  </button>
                {/if}
              {:else if item.id === "media"}
                {#if mediaPlaying}
                  <button type="button" class="pill-badge music-badge" onclick={() => openJump("system")}>
                    {#if mediaArt}
                      <img class="mini-art" class:spinning={mediaPlaying} src={mediaArt} alt="" />
                    {:else}
                      <Icon name="media" size={10} />
                    {/if}
                    <span class="eq-bars" aria-hidden="true"><i></i><i></i><i></i></span>
                  </button>
                {:else if item.mode === "always"}
                  <button type="button" class="pill-badge idle-badge" title="Media" onclick={() => openJump("system")}>
                    <Icon name="media" size={10} />
                  </button>
                {/if}
              {:else if item.id === "timer"}
                {#if timerSeconds > 0}
                  <span class="pill-badge timer-badge" class:pomo-focus={pomoPhase === "focus"} class:pomo-break={pomoPhase === "break"}>
                    <Icon name="timer" size={10} /> {pomoPhase === "focus" ? "Focus " : pomoPhase === "break" ? "Break " : ""}{timerText}
                  </span>
                {:else if item.mode === "always"}
                  <button type="button" class="pill-badge idle-badge" title="Timer" onclick={() => { openJump("system"); timerOpen = true; }}>
                    <Icon name="timer" size={10} />
                  </button>
                {/if}
              {:else if item.id === "dnd"}
                {#if dnd}
                  <button type="button" class="pill-badge dnd-badge" title="Do Not Disturb" onclick={() => openJump("notif")}>
                    <Icon name="moon" size={10} />
                  </button>
                {:else if item.mode === "always"}
                  <button type="button" class="pill-badge idle-badge" title="Do Not Disturb (Off)" onclick={() => openJump("notif")}>
                    <Icon name="moon" size={10} />
                  </button>
                {/if}
              {:else if item.id === "caffeine"}
                {#if caffeine}
                  <button type="button" class="pill-badge caf-badge" title="Caffeine Active" onclick={() => openJump("actions")}>
                    <Icon name="caffeine" size={10} />
                  </button>
                {:else if item.mode === "always"}
                  <button type="button" class="pill-badge idle-badge" title="Caffeine (Off)" onclick={() => openJump("actions")}>
                    <Icon name="caffeine" size={10} />
                  </button>
                {/if}
              {:else if item.id === "notif"}
                {#if notifications.length > 0}
                  <button type="button" class="pill-badge notif-badge" onclick={() => openJump("notif")}>
                    <Icon name="bell" size={10} /> {notifications.length}
                  </button>
                {:else if item.mode === "always"}
                  <button type="button" class="pill-badge idle-badge" title="No notifications" onclick={() => openJump("notif")}>
                    <Icon name="bell" size={10} />
                  </button>
                {/if}
              {:else if item.id.startsWith("plugin:")}
                {@const plug = pluginPills.find((p) => `plugin:${p.id}` === item.id)}
                {#if plug}
                  <button
                    type="button"
                    class="pill-badge plugin-pill"
                    style:background={`${plug.color || "#89b4fa"}22`}
                    style:border={`1px solid ${plug.color || "#89b4fa"}4d`}
                    style:color={plug.color || "#89b4fa"}
                    title={plug.tooltip || plug.name}
                    onclick={async (e) => {
                      e.stopPropagation();
                      const res = await safeInvoke<string | null>("trigger_plugin_click", { id: plug.id });
                      if (res) showBanner(res, 2000, resolveIcon(plug.icon, "plugin"), plug.color || "#89b4fa");
                      void refreshPluginPills();
                    }}
                  >
                    {#if plug.icon}
                      <Icon name={resolveIcon(plug.icon, "plugin")} size={10} color={plug.color || "#89b4fa"} />
                    {/if}
                    <span>{plug.text}</span>
                  </button>
                {/if}
              {/if}
            {/if}
          {/each}
          {#if timerSeconds > 0 && timerTotalSeconds > 0}
            <div class="pill-live-progress" aria-hidden="true">
              <div
                class="pill-live-fill"
                class:focus={pomoPhase === "focus"}
                class:brk={pomoPhase === "break"}
                style:width={`${timerProgressPct}%`}
              ></div>
            </div>
          {/if}
        </div>
      {:else if launcherOpen}
        <LauncherPanel
          mode={launcherMode}
          enabledModes={enabledLauncherModes}
          enableCalc={userSettings.launcher_calc !== false}
          enableActions={userSettings.launcher_actions !== false}
          enableTerminal={userSettings.launcher_terminal !== false}
          enableWeb={userSettings.launcher_web !== false}
          enableSnippets={userSettings.launcher_snippets !== false}
          enableAi={userSettings.ai_enabled === true}
          lang={userSettings.language}
          terminalApp={userSettings.terminal_app}
          aiModel={userSettings.ai_model}
          onModeChange={(next) => (launcherMode = next)}
          onClose={forceCollapse}
          onLaunchExec={async (appName, exec) => {
            launcherOpen = false;
            await setExpanded(false);
            await new Promise((r) => setTimeout(r, 40));
            await safeInvoke("launch_desktop_app", { exec });
            showBanner(`Opened ${appName}`, 1600, "search", "#89b4fa");
          }}
          onCopyResult={async (val) => {
            const ok = await safeInvoke("copy_clipboard_text", { text: val });
            if (ok === null) await navigator.clipboard?.writeText(val).catch(() => {});
            forceCollapse();
            showBanner(`Copied: ${val}`, 1800, "clip", "#a6e3a1");
          }}
          onQuickAction={(act) => void runLauncherQuickAction(act)}
        />
      {:else}
        <div class="dashboard">
          <CalendarCard
            items={agendaItems}
            tabConfig={userSettings.left_tabs}
            plugins={installedPlugins}
            lang={userSettings.language}
            weatherEnabled={userSettings.weather_enabled}
            weatherCity={userSettings.weather_city}
            weatherLat={userSettings.weather_lat}
            weatherLon={userSettings.weather_lon}
            onChange={(next) => {
              agendaItems = next;
              void safeInvoke("save_agenda", { items: next });
            }}
          />

          <div class="right-col" onwheel={handleRightWheel}>
            <header class="panel-header">
              <span>{dateStr} • {timeStr}</span>
              <div class="header-actions">
                <button
                  class="icon-btn"
                  title="App Launcher (Super+Space)"
                  aria-label="App Launcher"
                  onclick={() => { powerOpen = false; timerOpen = false; launcherOpen = true; }}
                >
                  <Icon name="search" size={11} />
                </button>
                <button
                  class="icon-btn"
                  class:has-text={timerSeconds > 0}
                  class:active={timerSeconds > 0 || timerOpen}
                  title="Timer & Pomodoro"
                  aria-label="Timer"
                  onclick={() => { powerOpen = false; timerOpen = !timerOpen; }}
                >
                  <Icon name="timer" size={11} />
                  {#if timerSeconds > 0}<span>{timerText}</span>{/if}
                </button>
                <button
                  class="icon-btn"
                  class:active={notchStyle === "theme"}
                  title={`Style: ${notchStyle}`}
                  aria-label="Toggle theme style"
                  onclick={() => patchSettings({ notch_style: notchStyle === "black" ? "theme" : "black" })}
                >
                  <Icon name="palette" size={11} />
                </button>
                <button
                  class="icon-btn"
                  class:active={settingsOpen}
                  title="Settings"
                  aria-label="Settings"
                  onclick={openSettings}
                >
                  <Icon name="settings" size={11} />
                </button>
                <button
                  class="icon-btn power-btn"
                  class:active={powerOpen}
                  title="Power Menu"
                  aria-label="Power Menu"
                  onclick={() => { timerOpen = false; confirmPower = null; powerOpen = !powerOpen; }}
                >
                  <Icon name="power" size={11} />
                </button>
              </div>
            </header>

            {#if timerOpen}
              <TimerPopover
                seconds={timerSeconds}
                totalSeconds={timerTotalSeconds}
                running={timerRunning}
                {pomoPhase}
                autoDnd={pomoAutoDnd}
                soundEnabled={timerSoundEnabled}
                lang={userSettings.language}
                onToggleAutoDnd={() => (pomoAutoDnd = !pomoAutoDnd)}
                onToggleSound={toggleTimerSound}
                onStart={startTimer}
                onTogglePause={() => (timerRunning = !timerRunning)}
                onReset={resetTimer}
                onClose={() => (timerOpen = false)}
              />
            {:else if powerOpen}
              <PowerPanel
                {confirmPower}
                lang={userSettings.language}
                onBack={() => { confirmPower = null; powerOpen = false; }}
                onAction={runPowerAction}
              />
            {:else}
              <nav class="tabs" onwheel={handleTabsWheel}>
                {#each visibleRightTabs as tab (tab.id)}
                  {#if tab.id === "system"}
                    <button class:active={sysTabId === "system"} onclick={() => (sysTabId = "system")}>
                      <Icon name="system" size={12} />{#if sysTabId === "system"}<span>{tr("tab.system")}</span>{/if}
                    </button>
                  {:else if tab.id === "notif"}
                    <button class:active={sysTabId === "notif"} onclick={() => (sysTabId = "notif")}>
                      <Icon name="bell" size={12} />{#if sysTabId === "notif"}<span>{tr("tab.notif")}</span>{/if}{#if notifications.length > 0}<span class="tab-count">{notifications.length}</span>{/if}
                    </button>
                  {:else if tab.id === "actions"}
                    <button class:active={sysTabId === "actions"} onclick={() => (sysTabId = "actions")}>
                      <Icon name="actions" size={12} />{#if sysTabId === "actions"}<span>{tr("tab.actions")}</span>{/if}
                    </button>
                  {:else if tab.id === "privacy"}
                    <button class:active={sysTabId === "privacy"} onclick={() => (sysTabId = "privacy")}>
                      <Icon name="privacy" size={12} />{#if sysTabId === "privacy"}<span>{tr("tab.privacy")}</span>{/if}
                    </button>
                  {:else if tab.id === "shelf"}
                    <button class:active={sysTabId === "shelf"} onclick={() => (sysTabId = "shelf")}>
                      <Icon name="shelf" size={12} />{#if sysTabId === "shelf"}<span>{tr("tab.shelf")}</span>{/if}{#if shelfItems.length > 0}<span class="tab-count shelf-cnt">{shelfItems.length}</span>{/if}
                    </button>
                  {:else if tab.id === "tools"}
                    <button class:active={sysTabId === "tools"} onclick={() => (sysTabId = "tools")}>
                      <Icon name="tools" size={12} />{#if sysTabId === "tools"}<span>{tr("tab.tools")}</span>{/if}
                    </button>
                  {:else if tab.id.startsWith("plugin:")}
                    {@const pMeta = installedPlugins.find((p) => `plugin:${p.id}` === tab.id)}
                    <button class:active={sysTabId === tab.id} onclick={() => (sysTabId = tab.id)}>
                      <Icon name={resolveIcon(pMeta?.icon || "plugin", "plugin")} size={12} />{#if sysTabId === tab.id}<span>{pMeta?.tab_label || pMeta?.name || tab.id.slice(7)}</span>{/if}
                    </button>
                  {/if}
                {/each}
              </nav>

              <div class="carousel-viewport">
                <div
                  class="carousel-track"
                  style:width={`${visibleRightTabs.length * 100}%`}
                  style:transform={`translateX(-${sysTabIdx * (100 / visibleRightTabs.length)}%)`}
                >
                  {#each visibleRightTabs as tab (tab.id)}
                    <div
                      class="slide"
                      style:width={`calc(100% / ${visibleRightTabs.length})`}
                      inert={tab.id !== sysTabId}
                    >
                      {#if tab.id === "system"}
                        <SystemTab
                          cpuPercent={stats.cpu_percent}
                          cpuTemp={stats.cpu_temp}
                          cpuName={stats.cpu_name}
                          ramText={`${stats.ram_used_gb.toFixed(1)}/${stats.ram_total_gb.toFixed(0)}G (${stats.ram_percent}%)`}
                          diskText={`${stats.disk_used_gb.toFixed(0)}/${stats.disk_total_gb.toFixed(0)}G (${stats.disk_percent}%)`}
                          {wifiSsid}
                          netSpeed={stats.net_speed}
                          {btOn}
                          {btDevice}
                          {volume}
                          {muted}
                          {brightness}
                          {mediaTitle}
                          {mediaArtist}
                          {mediaArt}
                          {mediaPlaying}
                          {mediaProgress}
                          batteryPercent={stats.battery_percent}
                          batteryStatus={stats.battery_status}
                          {powerProfile}
                          lang={userSettings.language}
                          onToggleMute={() => { muted = !muted; void safeInvoke("toggle_mute"); }}
                          onVolumeChange={(v) => { volume = v; void safeInvoke("set_volume", { volume: v }); }}
                          onBrightnessChange={(b) => { const safe = Math.max(5, b); brightness = safe; void safeInvoke("set_brightness", { brightness: safe }); }}
                          onCyclePower={() => void cyclePower()}
                          onToggleBt={() => { const next = !btOn; btOn = next; void safeInvoke("toggle_bluetooth", { enable: next }); }}
                          onMediaPlayPause={() => { mediaPlaying = !mediaPlaying; void safeInvoke("media_action", { action: "play-pause" }); }}
                          onMediaPrev={() => { mediaProgress = 0; void safeInvoke("media_action", { action: "prev" }); }}
                          onMediaNext={() => { mediaProgress = 0; void safeInvoke("media_action", { action: "next" }); }}
                          onSeek={(r) => { mediaProgress = r; void safeInvoke("media_seek", { ratio: r }); }}
                          onRefresh={() => void refreshStats()}
                        />
                      {:else if tab.id === "notif"}
                        <NotificationsPage
                          items={notifications}
                          {dnd}
                          lang={userSettings.language}
                          onToggleDnd={() => patchSettings({ dnd: !dnd })}
                          onClearAll={() => (notifications = [])}
                          onRemove={(id) => (notifications = notifications.filter((n) => n.id !== id))}
                          onActivate={(item) => {
                            notifications = notifications.filter((n) => n.id !== item.id);
                            void setExpanded(false);
                            void safeInvoke("focus_app_window", { app: item.app });
                          }}
                        />
                      {:else if tab.id === "actions"}
                        <ActionsTab
                          {powerProfile}
                          {caffeine}
                          {darkMode}
                          {dnd}
                          actionConfig={userSettings.action_items}
                          plugins={installedPlugins}
                          lang={userSettings.language}
                          onCyclePower={() => void cyclePower()}
                          onToggleCaffeine={async () => {
                            const next = await safeInvoke<boolean>("toggle_caffeine");
                            caffeine = next ?? !caffeine;
                          }}
                          onToggleDark={() => { darkMode = !darkMode; void safeInvoke("toggle_dark_mode", { dark: darkMode }); }}
                          onToggleDnd={() => patchSettings({ dnd: !dnd })}
                          onOpenSettings={openSettings}
                          onActionToast={async (msg) => {
                            if (msg.startsWith("Screenshot")) {
                              dropCooldownUntil = Date.now() + 1800;
                              await setExpanded(false);
                              await new Promise((r) => setTimeout(r, 190));
                              await safeInvoke("take_screenshot");
                              showBanner("Screenshot Saved!", 1800, "clip", "#94e2d5");
                              return;
                            }
                            dropCooldownUntil = Date.now() + 1600;
                            void setExpanded(false);
                            showBanner(msg, 1600);
                          }}
                        />
                      {:else if tab.id === "privacy"}
                        <PrivacyTab {micApps} {camApps} {screenShareApps} {scratchpadCount} lang={userSettings.language} />
                      {:else if tab.id === "shelf"}
                        <ShelfTab
                          items={shelfItems}
                          lang={userSettings.language}
                          onCopyItem={async (item) => {
                            if (inTauri) {
                              if (item.kind === "image") {
                                if (item.payload.startsWith("http://") || item.payload.startsWith("https://")) {
                                  await safeInvoke("copy_clipboard_image_url", { url: item.payload });
                                } else if (item.payload.startsWith("data:")) {
                                  const [hdr, b64] = item.payload.split(",", 2);
                                  const mime = item.mime || hdr.match(/^data:([^;]+)/)?.[1] || "image/png";
                                  if (b64) await safeInvoke("copy_clipboard_data", { mime, dataB64: b64 });
                                } else {
                                  await safeInvoke("copy_clipboard_path", { path: item.payload });
                                }
                              } else if (item.kind === "file") {
                                await safeInvoke("copy_clipboard_path", { path: item.payload });
                              } else {
                                await safeInvoke("copy_clipboard_text", { text: item.payload });
                              }
                            } else {
                              await navigator.clipboard?.writeText(item.payload).catch(() => {});
                            }
                            dropCooldownUntil = Date.now() + 1400;
                            void setExpanded(false);
                            showBanner(item.kind === "image" ? "Image Copied!" : "Copied!", 1500, "clip", "#a6e3a1");
                          }}
                          onRemove={(id) => persistShelf(shelfItems.filter((s) => s.id !== id))}
                          onClear={() => persistShelf([])}
                          onToast={(msg) => showBanner(msg, 2200, "shelf", "#a6e3a1")}
                        />
                      {:else if tab.id === "tools"}
                        <ToolsTab
                          {wifiSsid}
                          netSpeed={stats.net_speed}
                          lang={userSettings.language}
                          onPickScreenColor={pickScreenColorGlobal}
                          onToast={(msg) => showBanner(msg, 1500, "tools", "#94e2d5")}
                        />
                      {:else if tab.id.startsWith("plugin:")}
                        {@const pMeta = installedPlugins.find((p) => `plugin:${p.id}` === tab.id)}
                        <PluginTabView
                          pluginId={tab.id.slice(7)}
                          fallbackTitle={pMeta?.tab_label || pMeta?.name || tab.id.slice(7)}
                          onToast={(msg) => showBanner(msg, 1500, "plugin", "#94e2d5")}
                        />
                      {/if}
                    </div>
                  {/each}
                </div>
              </div>
            {/if}
          </div>
        </div>
      {/if}
    </NotchShape>
  </div>
</main>

{#if ctxMenu}
  <ContextMenu
    x={ctxMenu.x}
    y={ctxMenu.y}
    {notchStyle}
    {dnd}
    lang={userSettings.language}
    onClose={closeCtxMenu}
    onToggleStyle={() => patchSettings({ notch_style: notchStyle === "black" ? "theme" : "black" })}
    onToggleDnd={() => patchSettings({ dnd: !dnd })}
    onOpenSettings={openSettings}
    onReload={() => location.reload()}
    onQuit={() => { if (inTauri) void safeInvoke("quit_app"); else showBanner("Quit (Desktop only)", 1400); }}
  />
{/if}

{#if settingsOpen}
  <SettingsModal
    settings={userSettings}
    onUpdate={updateSettings}
    onClose={() => (settingsOpen = false)}
  />
{/if}
{/if}

<style>
  :global(*, *::before, *::after) { box-sizing: border-box; }
  :global(::-webkit-scrollbar) { width: 4px; height: 4px; }
  :global(::-webkit-scrollbar-track) { background: transparent; }
  :global(::-webkit-scrollbar-thumb) { background: rgba(255, 255, 255, 0.22); border-radius: 999px; }
  :global(html, body) {
    margin: 0; padding: 0; background: transparent; overflow: hidden; cursor: default;
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace; color: #eae2d4; user-select: none;
    touch-action: pan-y;
  }
  .stage { width: 100vw; display: flex; justify-content: center; align-items: flex-start; }
  .compact-row {
    position: relative; display: flex; gap: 8px; align-items: center; justify-content: center;
    font-size: 12px; font-weight: 700; line-height: 20px; min-width: 56px;
    animation: compactMorph 230ms cubic-bezier(0.32, 1.2, 0.6, 1);
  }
  .compact-row.idle-pill {
    animation: pillSettle 320ms cubic-bezier(0.32, 1.24, 0.58, 1);
  }
  .compact-row.idle-pill > :global(:not(.pill-live-progress)) {
    animation: pillItemPop 260ms cubic-bezier(0.34, 1.5, 0.64, 1) backwards;
  }
  .compact-row.idle-pill > :global(:nth-child(1)) { animation-delay: 45ms; }
  .compact-row.idle-pill > :global(:nth-child(2)) { animation-delay: 75ms; }
  .compact-row.idle-pill > :global(:nth-child(3)) { animation-delay: 105ms; }
  .compact-row.idle-pill > :global(:nth-child(4)) { animation-delay: 135ms; }
  .compact-row.idle-pill > :global(:nth-child(5)) { animation-delay: 165ms; }
  .compact-row.idle-pill > :global(:nth-child(n+6)) { animation-delay: 190ms; }
  @keyframes compactMorph {
    from { opacity: 0; filter: blur(4px); transform: scale(0.94); }
    to { opacity: 1; filter: blur(0); transform: scale(1); }
  }
  @keyframes pillSettle {
    from { opacity: 0; filter: blur(5px); transform: scale(0.86) translateY(-3px); }
    to { opacity: 1; filter: blur(0); transform: scale(1) translateY(0); }
  }
  @keyframes pillItemPop {
    0% { opacity: 0; filter: blur(3px); transform: scale(0.72) translateY(-2px); }
    70% { opacity: 1; filter: blur(0); transform: scale(1.06) translateY(0); }
    100% { opacity: 1; filter: blur(0); transform: scale(1) translateY(0); }
  }
  .osd-bar { position: relative; width: 180px; height: 6px; background: rgba(255, 255, 255, 0.16); border-radius: 999px; overflow: hidden; }
  .osd-bar.interactive {
    height: 8px; cursor: ew-resize; touch-action: none; overflow: visible;
    background: transparent;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1);
  }
  .osd-track {
    width: 100%; height: 100%; border-radius: 999px; overflow: hidden;
    background: rgba(255, 255, 255, 0.16); border: 1px solid rgba(255, 255, 255, 0.08);
    transition: background 140ms, border-color 140ms;
  }
  .osd-bar.interactive:hover .osd-track,
  .osd-bar.interactive.scrubbing .osd-track {
    background: rgba(255, 255, 255, 0.24); border-color: rgba(255, 255, 255, 0.18);
  }
  .osd-thumb {
    position: absolute; top: 50%; width: 12px; height: 12px; border-radius: 50%;
    background: #ffffff; pointer-events: none;
    transform: translate(-50%, -50%) scale(0);
    transition: transform 180ms cubic-bezier(0.34, 1.56, 0.64, 1), opacity 140ms;
    opacity: 0;
  }
  .osd-bar.interactive:hover .osd-thumb,
  .osd-bar.interactive.scrubbing .osd-thumb {
    transform: translate(-50%, -50%) scale(1);
    opacity: 1;
  }
  .osd-ico-btn {
    border: none; background: transparent; padding: 0; cursor: pointer;
    display: inline-flex; align-items: center; justify-content: center;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1);
  }
  .osd-ico-btn:hover { transform: scale(1.14); }
  .osd-ico-btn:active { transform: scale(0.86); }
  .osd-fill { height: 100%; border-radius: 999px; transition: width 70ms ease-out; }
  .osd-text { max-width: 240px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .osd-text.osd-pct { min-width: 34px; text-align: right; font-variant-numeric: tabular-nums; }
  .osd-img { width: 15px; height: 15px; border-radius: 4px; object-fit: cover; flex-shrink: 0; }
  .pill-badge {
    display: inline-flex; align-items: center; gap: 4px;
    padding: 1px 6px; border-radius: 999px; font: inherit; font-size: 10px; line-height: 14px; font-weight: 700; cursor: pointer;
    transition: transform 160ms cubic-bezier(0.34, 1.56, 0.64, 1), filter 140ms;
  }
  .pill-badge:hover { transform: translateY(-0.5px) scale(1.04); filter: brightness(1.14); }
  .pill-badge:active { transform: scale(0.92); }
  .cam-badge { background: rgba(166, 227, 161, 0.18); border: 1px solid rgba(166, 227, 161, 0.35); color: #a6e3a1; padding: 1px 5px; }
  .mic-badge { background: rgba(250, 179, 135, 0.18); border: 1px solid rgba(250, 179, 135, 0.35); color: #fab387; padding: 1px 5px; }
  .share-badge { background: rgba(243, 139, 168, 0.18); border: 1px solid rgba(243, 139, 168, 0.35); color: #f38ba8; padding: 1px 5px; }
  .scratch-badge { background: rgba(203, 166, 247, 0.18); border: 1px solid rgba(203, 166, 247, 0.35); color: #cba6f7; padding: 1px 5px; }
  .music-badge { background: rgba(245, 194, 231, 0.14); border: 1px solid rgba(245, 194, 231, 0.28); color: #f5c2e7; padding: 1px 6px 1px 3px; }
  .mini-art { width: 13px; height: 13px; border-radius: 50%; object-fit: cover; flex-shrink: 0; }
  .mini-art.spinning { animation: vinylSpin 7s linear infinite; }
  @keyframes vinylSpin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
  .eq-bars { display: inline-flex; align-items: flex-end; gap: 1.5px; height: 10px; }
  .eq-bars i { width: 2px; height: 9px; border-radius: 2px; background: #f5c2e7; transform-origin: bottom; animation: eqBounce 0.75s ease-in-out infinite alternate; }
  .eq-bars i:nth-child(2) { animation-delay: 0.22s; }
  .eq-bars i:nth-child(3) { animation-delay: 0.42s; }
  @keyframes eqBounce {
    from { transform: scaleY(0.32); }
    to { transform: scaleY(1); }
  }
  .timer-badge { background: rgba(137, 180, 250, 0.16); border: 1px solid rgba(137, 180, 250, 0.28); color: #89b4fa; }
  .timer-badge.pomo-focus { background: rgba(203, 166, 247, 0.2); border-color: rgba(203, 166, 247, 0.4); color: #cba6f7; }
  .timer-badge.pomo-break { background: rgba(166, 227, 161, 0.18); border-color: rgba(166, 227, 161, 0.35); color: #a6e3a1; }
  .clickable-osd { cursor: pointer; }
  .ws-row { gap: 4px; }
  .ws-dot {
    min-width: 18px; height: 18px; padding: 0 5px; border-radius: 999px;
    border: 1px solid rgba(255, 255, 255, 0.12); background: rgba(255, 255, 255, 0.08);
    color: #9e9689; font: inherit; font-size: 10px; font-weight: 700; cursor: pointer;
    display: inline-flex; align-items: center; justify-content: center;
    transition: transform 200ms cubic-bezier(0.34, 1.56, 0.64, 1), background 150ms, color 150ms, box-shadow 180ms;
  }
  .ws-dot:hover { transform: scale(1.12); color: #eae2d4; }
  .ws-dot:active { transform: scale(0.9); }
  .ws-dot.active {
    background: var(--accent, #89b4fa); border-color: var(--accent, #89b4fa); color: #11111b;
    box-shadow: 0 0 10px rgba(var(--accent-rgb, 137, 180, 250), 0.55);
    animation: wsPop 260ms cubic-bezier(0.34, 1.56, 0.64, 1);
  }
  @keyframes wsPop {
    0% { transform: scale(0.82); }
    65% { transform: scale(1.18); }
    100% { transform: scale(1); }
  }
  .dnd-badge { background: rgba(243, 139, 168, 0.18); border: 1px solid rgba(243, 139, 168, 0.35); color: #f38ba8; padding: 1px 5px; }
  .caf-badge { background: rgba(203, 166, 247, 0.18); border: 1px solid rgba(203, 166, 247, 0.35); color: #cba6f7; padding: 1px 5px; }
  .notif-badge { background: rgba(249, 226, 175, 0.16); border: 1px solid rgba(249, 226, 175, 0.28); color: #f9e2af; }
  .garuda-badge { background: transparent; border: none; padding: 0 2px; }
  .idle-badge { background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.12); color: #9e9689; padding: 1px 5px; }
  .bat-badge { background: rgba(255, 255, 255, 0.1); border: 1px solid rgba(255, 255, 255, 0.14); color: #eae2d4; padding: 1px 6px; font-variant-numeric: tabular-nums; }
  .bat-badge.charging { background: rgba(166, 227, 161, 0.18); border-color: rgba(166, 227, 161, 0.35); color: #a6e3a1; }
  .bat-badge.low { background: rgba(243, 139, 168, 0.2); border-color: rgba(243, 139, 168, 0.4); color: #f38ba8; }
  .stat-pill { padding: 1px 6px; font-variant-numeric: tabular-nums; }
  .cpu-pill { background: rgba(137, 180, 250, 0.14); border: 1px solid rgba(137, 180, 250, 0.28); color: #89b4fa; }
  .ram-pill { background: rgba(203, 166, 247, 0.14); border: 1px solid rgba(203, 166, 247, 0.28); color: #cba6f7; }
  .disk-pill { background: rgba(250, 179, 135, 0.14); border: 1px solid rgba(250, 179, 135, 0.28); color: #fab387; }
  .stat-pill.high { background: rgba(243, 139, 168, 0.2); border-color: rgba(243, 139, 168, 0.4); color: #f38ba8; }

  @keyframes panelIn {
    from { opacity: 0; filter: blur(6px); transform: translateY(-6px) scale(0.94); }
    to { opacity: 1; filter: blur(0); transform: translateY(0) scale(1); }
  }
  .dashboard { width: 616px; height: 274px; display: flex; gap: 10px; padding: 4px 0 6px; animation: panelIn 290ms cubic-bezier(0.32, 1.25, 0.6, 1); }
  @keyframes fadeIn {
    from { opacity: 0; }
    to { opacity: 1; }
  }
  .right-col { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 8px; }
  .panel-header { display: flex; justify-content: space-between; align-items: center; font-size: 11px; color: #9e9689; }
  .header-actions { display: flex; align-items: center; gap: 5px; }
  .icon-btn {
    height: 22px; min-width: 22px; padding: 0 5px;
    display: inline-flex; align-items: center; justify-content: center; gap: 4px;
    background: rgba(255, 255, 255, 0.09); border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 999px; color: #d0c8ba; font: inherit; font-size: 10px; font-weight: 700;
    cursor: pointer; transition: transform 160ms cubic-bezier(0.34, 1.56, 0.64, 1), background 130ms, color 130ms, border-color 130ms;
  }
  .icon-btn.has-text { padding: 0 8px; }
  .icon-btn:hover { background: rgba(255, 255, 255, 0.18); color: #eae2d4; transform: scale(1.06); }
  .icon-btn:active { transform: scale(0.91); }
  .icon-btn.active { background: rgba(137, 180, 250, 0.2); border-color: rgba(137, 180, 250, 0.35); color: #89b4fa; }
  .icon-btn.power-btn { color: #f38ba8; }
  .icon-btn.power-btn:hover, .icon-btn.power-btn.active { background: rgba(243, 139, 168, 0.22); border-color: rgba(243, 139, 168, 0.38); color: #f38ba8; }

  .tabs {
    display: flex; align-items: center; gap: 3px;
    padding: 3px; border-radius: 10px;
    background: rgba(0, 0, 0, 0.34); border: 1px solid rgba(255, 255, 255, 0.08);
  }
  .tabs button {
    display: flex; align-items: center; justify-content: center; gap: 5px;
    background: transparent; border: none; color: #9e9689;
    padding: 4px 8px; border-radius: 7px; cursor: pointer; font: inherit; font-size: 10.5px;
    transition: transform 170ms cubic-bezier(0.34, 1.56, 0.64, 1), background 140ms, color 140ms, padding 160ms cubic-bezier(0.34, 1.4, 0.64, 1), box-shadow 140ms;
  }
  .tabs button:hover { background: rgba(255, 255, 255, 0.08); color: #eae2d4; }
  .tabs button:active { transform: scale(0.94); }
  .tabs button.active {
    background: rgba(255, 255, 255, 0.14); color: #eae2d4; font-weight: 700; padding: 4px 10px;
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.35), inset 0 0 0 1px rgba(255, 255, 255, 0.12);
  }
  .tab-count { background: rgba(249, 226, 175, 0.2); color: #f9e2af; font-size: 9px; padding: 0 5px; border-radius: 999px; line-height: 14px; }
  .tab-count.shelf-cnt { background: rgba(137, 180, 250, 0.2); color: #89b4fa; }

  .carousel-viewport { flex: 1; overflow: hidden; min-width: 0; }
  .carousel-track { display: flex; width: 600%; height: 100%; transition: transform 270ms cubic-bezier(0.32, 1.15, 0.6, 1); }
  .slide { width: calc(100% / 6); height: 100%; min-width: 0; flex-shrink: 0; overflow-y: auto; overflow-x: hidden; }
  :global(.dashboard button:focus-visible),
  :global(.dashboard [role="button"]:focus-visible),
  :global(.dashboard [role="slider"]:focus-visible) {
    outline: 1.5px solid var(--accent, #89b4fa);
    outline-offset: 1px;
  }
  .pill-live-progress {
    position: absolute; left: 4px; right: 4px; bottom: -4px; height: 2px;
    border-radius: 999px; background: rgba(255, 255, 255, 0.12); overflow: hidden; pointer-events: none;
  }
  .pill-live-fill {
    height: 100%; background: var(--accent, #89b4fa); transition: width 450ms linear;
  }
  .pill-live-fill.focus { background: #cba6f7; }
  .pill-live-fill.brk { background: #a6e3a1; }
</style>
