<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
  import {
    copyDroppedData,
    DEFAULT_SETTINGS,
    safeInvoke,
    type AgendaItem,
    type FastOsdState,
    type NotchSnapshot,
    type NotifPayload,
    type SystemStats,
    type UserSettings,
  } from "./lib/ipc";
  import Icon from "./lib/components/Icon.svelte";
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

  const isSettingsWin = typeof window !== "undefined" && new URLSearchParams(window.location.search).get("window") === "settings";
  const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

  let hovered = $state(false);
  let sysTab = $state<0 | 1 | 2 | 3 | 4>(0);
  let userSettings = $state<UserSettings>({ ...DEFAULT_SETTINGS });
  const notchStyle = $derived(userSettings.notch_style);
  const dnd = $derived(userSettings.dnd);
  const compactMinWidth = $derived(
    userSettings.notch_scale === "compact" ? 96 : userSettings.notch_scale === "wide" ? 142 : 112,
  );
  let dropActive = $state(false);
  let bannerText = $state("");
  let bannerIcon = $state<"clip" | "volume" | "muted" | "brightness" | "privacy" | "bell" | "media" | "cam" | "mic">("clip");
  let bannerColor = $state("#a6e3a1");
  let bannerValue = $state<number | null>(null);
  let bannerGradient = $state("");
  let bannerImage = $state("");
  let powerOpen = $state(false);
  let timerOpen = $state(false);
  let timerRunning = $state(false);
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
  let mediaPlaying = $state(false);
  let mediaProgress = $state(0);
  let micApps = $state<string[]>([]);
  let camApps = $state<string[]>([]);
  let timerSeconds = $state(0);
  let notifications = $state<NotifItem[]>([]);
  let agendaItems = $state<AgendaItem[]>([]);
  let shelfItems = $state<ShelfItem[]>([]);
  const firedReminders = new Set<string>();
  let dropCooldownUntil = 0;
  let mediaInit = false;
  let prevTrackKey = "";
  let prevMediaPlaying = false;
  let privacyInit = false;
  let prevCamCount = 0;
  let prevMicCount = 0;

  const fillColor = $derived(notchStyle === "black" ? "#000000" : "#141314");
  const strokeColor = $derived(
    dropActive || bannerText
      ? "rgba(199, 197, 211, 0.6)"
      : notchStyle === "black" ? "transparent" : "rgba(199, 197, 211, 0.25)",
  );
  const timerText = $derived.by(() => {
    const m = Math.floor(timerSeconds / 60);
    const s = timerSeconds % 60;
    return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  });

  let osdInit = false;
  let osdBusy = false;
  let prevCaps = false;

  function showBanner(
    msg: string,
    ms = 2200,
    icon: "clip" | "volume" | "muted" | "brightness" | "privacy" | "bell" | "media" | "cam" | "mic" = "clip",
    color = "#a6e3a1",
    value: number | null = null,
    gradient = "",
    image = "",
  ) {
    bannerText = msg;
    bannerIcon = icon;
    bannerColor = color;
    bannerValue = value;
    bannerGradient = gradient;
    bannerImage = image;
    if (bannerTimer) clearTimeout(bannerTimer);
    bannerTimer = setTimeout(() => { bannerText = ""; bannerValue = null; bannerImage = ""; }, ms);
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
        osdInit = true;
        return;
      }
      if (osd.muted !== muted || osd.volume !== volume) {
        muted = osd.muted;
        volume = osd.volume;
        if (!hovered) {
          showBanner(
            osd.muted ? "Muted" : `${osd.volume}%`,
            1600,
            osd.muted ? "muted" : "volume",
            "#f5c2e7",
            osd.muted ? 0 : osd.volume,
            "linear-gradient(90deg, #f5c2e7, #cba6f7)",
          );
        }
      } else if (osd.brightness !== brightness) {
        brightness = osd.brightness;
        if (!hovered) {
          showBanner(
            `${osd.brightness}%`,
            1600,
            "brightness",
            "#f9e2af",
            osd.brightness,
            "linear-gradient(90deg, #f9e2af, #fab387)",
          );
        }
      } else if (osd.caps_lock !== prevCaps) {
        prevCaps = osd.caps_lock;
        if (!hovered) showBanner(osd.caps_lock ? "CAPS ON" : "CAPS OFF", 1400, "privacy", osd.caps_lock ? "#f38ba8" : "#a6e3a1");
      }
    } finally {
      osdBusy = false;
    }
  }

  function updateClock() {
    const now = new Date();
    timeStr = now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
    dateStr = now.toLocaleDateString("en-US", { weekday: "long", month: "short", day: "numeric" });
  }

  function updateSettings(next: UserSettings) {
    userSettings = next;
    void safeInvoke("save_settings", { settings: next });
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
    if (trackChanged && !hovered && !dnd && userSettings.media_osd) {
      const label = snap.media.artist && snap.media.artist !== "Unknown Artist"
        ? `${snap.media.title} — ${snap.media.artist}`
        : snap.media.title;
      showBanner(label, userSettings.osd_duration_ms, "media", "#fab387", null, "", snap.media.art_url);
    }
  }

  async function setExpanded(next: boolean) {
    if (hovered === next) return;
    hovered = next;
    if (!next) {
      powerOpen = false;
      timerOpen = false;
      confirmPower = null;
    }
    try {
      await invoke("set_notch_expanded", { expanded: next });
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
    if (ctxMenu) return;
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
    const nextVol = Math.max(0, Math.min(100, volume + steps * 2));
    if (nextVol !== volume) {
      volume = nextVol;
      muted = false;
      void safeInvoke("set_volume", { volume: nextVol });
    }
    showBanner(`${volume}%`, 1400, "volume", "#f5c2e7", volume, "linear-gradient(90deg, #f5c2e7, #cba6f7)");
  }

  function openJump(tab: 0 | 1 | 2 | 3 | 4 = 0) {
    if (enterTimer) clearTimeout(enterTimer);
    bannerText = "";
    sysTab = tab;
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
    sysTab = ((sysTab + (d > 0 ? 1 : -1) + 5) % 5) as 0 | 1 | 2 | 3 | 4;
  }

  function handleRightWheel(e: WheelEvent) {
    const isHoriz = Math.abs(e.deltaX) > Math.abs(e.deltaY) || e.shiftKey;
    if (!isHoriz) return;
    e.preventDefault();
    const now = Date.now();
    if (now - lastSwipe < 220) return;
    lastSwipe = now;
    const d = e.shiftKey ? e.deltaY : e.deltaX;
    sysTab = ((sysTab + (d > 0 ? 1 : -1) + 5) % 5) as 0 | 1 | 2 | 3 | 4;
  }

  function startTimer(mins: number) {
    timerSeconds = mins * 60;
    timerRunning = true;
    timerOpen = false;
  }

  function resetTimer() {
    timerSeconds = 0;
    timerRunning = false;
  }

  function persistShelf(next: ShelfItem[]) {
    shelfItems = next;
    void safeInvoke("save_shelf", { items: next });
  }

  function stashShelf(kind: ShelfItem["kind"], label: string, payload: string, mime?: string) {
    const t = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
    persistShelf([{ id: Date.now(), kind, label, payload, mime, time: t }, ...shelfItems].slice(0, 12));
  }

  async function handleDrop(e: DragEvent) {
    e.preventDefault();
    dropActive = false;
    dropCooldownUntil = Date.now() + 2000;
    void setExpanded(false);
    const dt = e.dataTransfer;
    const droppedFile = dt?.files?.[0];
    const droppedText = dt?.getData("text/uri-list")?.trim() || dt?.getData("text/plain")?.trim() || "";
    // Extract DataTransfer payload synchronously before any await
    const label = await copyDroppedData(dt, (progress) => {
      showBanner(progress, 4000, "clip", "#89b4fa");
    });
    if (droppedFile) {
      stashShelf(droppedFile.type.startsWith("image/") ? "image" : "file", droppedFile.name, droppedFile.name, droppedFile.type);
    } else if (droppedText) {
      const isImg = label === "Image Copied!";
      stashShelf(isImg ? "image" : "text", droppedText.slice(0, 48), droppedText);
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
      if (saved) userSettings = { ...DEFAULT_SETTINGS, ...saved };
    });
    const unlistenSettings = inTauri
      ? listen<UserSettings>("notch://settings-updated", (ev) => {
          userSettings = { ...DEFAULT_SETTINGS, ...ev.payload };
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
        forceCollapse();
        return;
      }
      if (!hovered || timerOpen || powerOpen) return;
      const tag = (document.activeElement as HTMLElement | null)?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA") return;
      if (e.key >= "1" && e.key <= "5") {
        sysTab = (Number(e.key) - 1) as 0 | 1 | 2 | 3 | 4;
      } else if (e.code === "Space") {
        e.preventDefault();
        mediaPlaying = !mediaPlaying;
        void safeInvoke("media_action", { action: "play-pause" });
      }
    };
    const onVisibility = () => { if (document.hidden) forceCollapse(); };
    const onContextMenu = (e: MouseEvent) => e.preventDefault();
    document.addEventListener("mouseleave", handleMouseLeave);
    document.addEventListener("visibilitychange", onVisibility);
    document.addEventListener("contextmenu", onContextMenu);
    window.addEventListener("blur", forceCollapse);
    window.addEventListener("keydown", onKeyDown);
    const unlistenLeave = inTauri ? listen("notch://pointer-left", () => handleMouseLeave()) : null;
    const unlistenNotif = inTauri ? listen<NotifPayload>("notch://notification", (ev) => handleIncomingNotif(ev.payload)) : null;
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
              stashShelf(label === "Image Copied!" ? "image" : "file", base, firstPath);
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
          handleIncomingNotif({
            id: Date.now(),
            app: "Timer",
            icon: "",
            summary: "Timer Finished!",
            body: "Countdown completed",
          });
        }
      }
    }, 1000);
    const sId = setInterval(() => void refreshStats(), 2000);
    const oId = setInterval(() => void pollFastOsd(), 300);
    void pollFastOsd();
    return () => {
      clearInterval(cId);
      clearInterval(sId);
      clearInterval(oId);
      if (unlistenSettings) void unlistenSettings.then((fn) => fn());
      if (unlistenLeave) void unlistenLeave.then((fn) => fn());
      if (unlistenNotif) void unlistenNotif.then((fn) => fn());
      if (unlistenDrag) void unlistenDrag.then((fn) => fn());
      document.removeEventListener("mouseleave", handleMouseLeave);
      document.removeEventListener("visibilitychange", onVisibility);
      document.removeEventListener("contextmenu", onContextMenu);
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
      bottomRadius={hovered ? 20 : 14}
      minWidth={compactMinWidth}
      animSpeed={userSettings.anim_speed}
    >
      {#if dropActive}
        <div class="compact-row"><Icon name="clip" size={12} color="#89b4fa" /> Drop to Copy</div>
      {:else if bannerText}
        <div class="compact-row">
          {#if bannerImage}
            <img class="osd-img" src={bannerImage} alt="" />
          {:else}
            <Icon name={bannerIcon} size={12} color={bannerColor} />
          {/if}
          {#if bannerValue !== null}
            <div class="osd-bar">
              <div class="osd-fill" style:width={`${bannerValue}%`} style:background={bannerGradient}></div>
            </div>
          {/if}
          <span class="osd-text">{bannerText}</span>
        </div>
      {:else if !hovered}
        <div class="compact-row">
          <span>{timeStr}</span>
          {#if camApps.length > 0}
            <button type="button" class="pill-badge cam-badge" title={`Camera: ${camApps.join(", ")}`} onclick={() => openJump(2)}>
              <Icon name="cam" size={10} />
            </button>
          {/if}
          {#if micApps.length > 0}
            <button type="button" class="pill-badge mic-badge" title={`Mic: ${micApps.join(", ")}`} onclick={() => openJump(2)}>
              <Icon name="mic" size={10} />
            </button>
          {/if}
          {#if mediaPlaying}
            <button type="button" class="pill-badge music-badge" onclick={() => openJump(0)}>
              {#if mediaArt}
                <img class="mini-art" src={mediaArt} alt="" />
              {:else}
                <Icon name="media" size={10} />
              {/if}
              <span class="eq-bars" aria-hidden="true"><i></i><i></i><i></i></span>
            </button>
          {/if}
          {#if timerSeconds > 0}<span class="pill-badge timer-badge"><Icon name="timer" size={10} /> {timerText}</span>{/if}
          {#if dnd}
            <button type="button" class="pill-badge dnd-badge" title="Do Not Disturb" onclick={() => openJump(3)}>
              <Icon name="moon" size={10} />
            </button>
          {/if}
          {#if caffeine}
            <button type="button" class="pill-badge caf-badge" title="Caffeine Active" onclick={() => openJump(1)}>
              <Icon name="caffeine" size={10} />
            </button>
          {/if}
          {#if notifications.length > 0}
            <button type="button" class="pill-badge notif-badge" onclick={() => openJump(3)}>
              <Icon name="bell" size={10} /> {notifications.length}
            </button>
          {/if}
        </div>
      {:else}
        <div class="dashboard">
          <CalendarCard
            items={agendaItems}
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
                running={timerRunning}
                onStart={startTimer}
                onTogglePause={() => (timerRunning = !timerRunning)}
                onReset={resetTimer}
                onClose={() => (timerOpen = false)}
              />
            {:else if powerOpen}
              <div class="power-panel">
                <div class="power-head">
                  <button class="back-link" onclick={() => { confirmPower = null; powerOpen = false; }}>
                    <Icon name="back" size={12} /> Power Session
                  </button>
                </div>
                <div class="power-grid">
                  <button class="power-card" onclick={() => runPowerAction("lock")}>
                    <Icon name="lock" size={15} color="#89b4fa" />
                    <span>Lock</span>
                  </button>
                  <button class="power-card" onclick={() => runPowerAction("suspend")}>
                    <Icon name="moon" size={15} color="#cba6f7" />
                    <span>Sleep</span>
                  </button>
                  <button class="power-card warn" onclick={() => runPowerAction("reboot")}>
                    <Icon name="reboot" size={15} color="#fab387" />
                    <span>{confirmPower === "reboot" ? "Confirm Reboot?" : "Reboot"}</span>
                  </button>
                  <button class="power-card danger" onclick={() => runPowerAction("poweroff")}>
                    <Icon name="power" size={15} color="#f38ba8" />
                    <span>{confirmPower === "poweroff" ? "Confirm Off?" : "Shut Down"}</span>
                  </button>
                </div>
              </div>
            {:else}
              <nav class="tabs" onwheel={handleTabsWheel}>
                <button class:active={sysTab === 0} onclick={() => (sysTab = 0)}>
                  <Icon name="system" size={12} />{#if sysTab === 0}<span>System & Media</span>{/if}
                </button>
                <button class:active={sysTab === 1} onclick={() => (sysTab = 1)}>
                  <Icon name="actions" size={12} />{#if sysTab === 1}<span>Action Center</span>{/if}
                </button>
                <button class:active={sysTab === 2} onclick={() => (sysTab = 2)}>
                  <Icon name="privacy" size={12} />{#if sysTab === 2}<span>Privacy</span>{/if}
                </button>
                <button class:active={sysTab === 3} onclick={() => (sysTab = 3)}>
                  <Icon name="bell" size={12} />{#if sysTab === 3}<span>Notifications</span>{/if}{#if notifications.length > 0}<span class="tab-count">{notifications.length}</span>{/if}
                </button>
                <button class:active={sysTab === 4} onclick={() => (sysTab = 4)}>
                  <Icon name="shelf" size={12} />{#if sysTab === 4}<span>Shelf</span>{/if}{#if shelfItems.length > 0}<span class="tab-count shelf-cnt">{shelfItems.length}</span>{/if}
                </button>
              </nav>

              <div class="carousel-viewport">
                <div class="carousel-track" style:transform={`translateX(-${sysTab * 20}%)`}>
                  <div class="slide">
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
                  </div>
                  <div class="slide">
                    <ActionsTab
                      {powerProfile}
                      {caffeine}
                      {darkMode}
                      {dnd}
                      onCyclePower={() => void cyclePower()}
                      onToggleCaffeine={async () => {
                        const next = await safeInvoke<boolean>("toggle_caffeine");
                        caffeine = next ?? !caffeine;
                      }}
                      onToggleDark={() => { darkMode = !darkMode; void safeInvoke("toggle_dark_mode", { dark: darkMode }); }}
                      onToggleDnd={() => patchSettings({ dnd: !dnd })}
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
                  </div>
                  <div class="slide">
                    <PrivacyTab {micApps} {camApps} />
                  </div>
                  <div class="slide">
                    <NotificationsPage
                      items={notifications}
                      {dnd}
                      onToggleDnd={() => patchSettings({ dnd: !dnd })}
                      onClearAll={() => (notifications = [])}
                      onRemove={(id) => (notifications = notifications.filter((n) => n.id !== id))}
                      onActivate={(item) => {
                        notifications = notifications.filter((n) => n.id !== item.id);
                        void setExpanded(false);
                        void safeInvoke("focus_app_window", { app: item.app });
                      }}
                    />
                  </div>
                  <div class="slide">
                    <ShelfTab
                      items={shelfItems}
                      onCopyItem={async (item) => {
                        if (inTauri) {
                          if (item.kind === "file" || (item.kind === "image" && !item.payload.startsWith("data:"))) {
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
                    />
                  </div>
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
  }
  .stage { width: 100vw; display: flex; justify-content: center; align-items: flex-start; }
  .compact-row { display: flex; gap: 8px; align-items: center; justify-content: center; font-size: 12px; font-weight: 700; line-height: 20px; min-width: 56px; animation: fadeIn 150ms ease-out; }
  .osd-bar { width: 72px; height: 5px; background: rgba(255, 255, 255, 0.2); border-radius: 999px; overflow: hidden; }
  .osd-fill { height: 100%; border-radius: 999px; transition: width 120ms ease-out; }
  .osd-text { max-width: 240px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .osd-img { width: 15px; height: 15px; border-radius: 4px; object-fit: cover; flex-shrink: 0; }
  .pill-badge {
    display: inline-flex; align-items: center; gap: 4px;
    padding: 1px 6px; border-radius: 999px; font: inherit; font-size: 10px; line-height: 14px; font-weight: 700; cursor: pointer;
  }
  .cam-badge { background: rgba(166, 227, 161, 0.18); border: 1px solid rgba(166, 227, 161, 0.35); color: #a6e3a1; padding: 1px 5px; }
  .mic-badge { background: rgba(250, 179, 135, 0.18); border: 1px solid rgba(250, 179, 135, 0.35); color: #fab387; padding: 1px 5px; }
  .music-badge { background: rgba(245, 194, 231, 0.14); border: 1px solid rgba(245, 194, 231, 0.28); color: #f5c2e7; padding: 1px 6px 1px 3px; }
  .mini-art { width: 13px; height: 13px; border-radius: 50%; object-fit: cover; flex-shrink: 0; }
  .eq-bars { display: inline-flex; align-items: flex-end; gap: 1.5px; height: 10px; }
  .eq-bars i { width: 2px; height: 9px; border-radius: 2px; background: #f5c2e7; transform-origin: bottom; animation: eqBounce 0.75s ease-in-out infinite alternate; }
  .eq-bars i:nth-child(2) { animation-delay: 0.22s; }
  .eq-bars i:nth-child(3) { animation-delay: 0.42s; }
  @keyframes eqBounce {
    from { transform: scaleY(0.32); }
    to { transform: scaleY(1); }
  }
  .timer-badge { background: rgba(137, 180, 250, 0.16); border: 1px solid rgba(137, 180, 250, 0.28); color: #89b4fa; }
  .dnd-badge { background: rgba(243, 139, 168, 0.18); border: 1px solid rgba(243, 139, 168, 0.35); color: #f38ba8; padding: 1px 5px; }
  .caf-badge { background: rgba(203, 166, 247, 0.18); border: 1px solid rgba(203, 166, 247, 0.35); color: #cba6f7; padding: 1px 5px; }
  .notif-badge { background: rgba(249, 226, 175, 0.16); border: 1px solid rgba(249, 226, 175, 0.28); color: #f9e2af; }

  .dashboard { width: 616px; height: 274px; display: flex; gap: 10px; padding: 4px 0 6px; animation: panelIn 180ms cubic-bezier(0.22, 1, 0.36, 1); }

  @keyframes panelIn {
    from { opacity: 0; transform: translateY(-6px) scale(0.985); }
    to { opacity: 1; transform: translateY(0) scale(1); }
  }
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
    cursor: pointer; transition: background 130ms, color 130ms, border-color 130ms;
  }
  .icon-btn.has-text { padding: 0 8px; }
  .icon-btn:hover { background: rgba(255, 255, 255, 0.18); color: #eae2d4; }
  .icon-btn.active { background: rgba(137, 180, 250, 0.2); border-color: rgba(137, 180, 250, 0.35); color: #89b4fa; }
  .icon-btn.power-btn { color: #f38ba8; }
  .icon-btn.power-btn:hover, .icon-btn.power-btn.active { background: rgba(243, 139, 168, 0.22); border-color: rgba(243, 139, 168, 0.38); color: #f38ba8; }

  .power-panel { flex: 1; display: flex; flex-direction: column; gap: 8px; animation: fadeIn 150ms ease-out; }
  .power-head { display: flex; align-items: center; }
  .back-link { display: inline-flex; align-items: center; gap: 5px; background: none; border: none; padding: 0; color: #eae2d4; font: inherit; font-size: 11px; font-weight: 700; cursor: pointer; }
  .power-grid { flex: 1; display: grid; grid-template-columns: repeat(2, 1fr); gap: 8px; }
  .power-card {
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px;
    background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 10px; color: #eae2d4; font: inherit; font-size: 11px; font-weight: 700;
    cursor: pointer; transition: background 120ms;
  }
  .power-card:hover { background: rgba(255, 255, 255, 0.15); }
  .power-card.warn { color: #fab387; }
  .power-card.danger { color: #f38ba8; }

  .tabs { display: flex; align-items: center; gap: 3px; }
  .tabs button { display: flex; align-items: center; gap: 5px; background: transparent; border: none; color: #9e9689; padding: 4px 7px; border-radius: 999px; cursor: pointer; font: inherit; font-size: 11px; transition: background 140ms, color 140ms, padding 140ms; }
  .tabs button:hover { background: rgba(255, 255, 255, 0.1); }
  .tabs button.active { background: rgba(199, 197, 211, 0.22); color: #c7c5d3; font-weight: 700; padding: 4px 10px; }
  .tab-count { background: rgba(249, 226, 175, 0.2); color: #f9e2af; font-size: 9px; padding: 0 5px; border-radius: 999px; line-height: 14px; }
  .tab-count.shelf-cnt { background: rgba(137, 180, 250, 0.2); color: #89b4fa; }

  .carousel-viewport { flex: 1; overflow: hidden; min-width: 0; }
  .carousel-track { display: flex; width: 500%; height: 100%; transition: transform 200ms cubic-bezier(0.22, 1, 0.36, 1); }
  .slide { width: 20%; height: 100%; min-width: 0; flex-shrink: 0; overflow-y: auto; overflow-x: hidden; }
</style>
