<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
  import {
    copyDroppedData,
    safeInvoke,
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

  let hovered = $state(false);
  let rightPage = $state<0 | 1>(0);
  let sysTab = $state<0 | 1 | 2>(0);
  let notchStyle = $state<"black" | "theme">("black");
  let dropActive = $state(false);
  let bannerText = $state("");
  let bannerIcon = $state<"clip" | "volume" | "muted" | "brightness" | "privacy" | "bell" | "media">("clip");
  let bannerColor = $state("#a6e3a1");
  let bannerValue = $state<number | null>(null);
  let bannerGradient = $state("");
  let timeStr = $state("");
  let dateStr = $state("");
  let leaveTimer: ReturnType<typeof setTimeout> | undefined;
  let bannerTimer: ReturnType<typeof setTimeout> | undefined;
  let lastSwipe = 0;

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
  let dnd = $state(false);
  let notifications = $state<NotifItem[]>([]);
  let dropCooldownUntil = 0;
  let mediaInit = false;
  let prevTrackKey = "";
  let prevMediaPlaying = false;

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
    icon: "clip" | "volume" | "muted" | "brightness" | "privacy" | "bell" | "media" = "clip",
    color = "#a6e3a1",
    value: number | null = null,
    gradient = "",
  ) {
    bannerText = msg;
    bannerIcon = icon;
    bannerColor = color;
    bannerValue = value;
    bannerGradient = gradient;
    if (bannerTimer) clearTimeout(bannerTimer);
    bannerTimer = setTimeout(() => { bannerText = ""; bannerValue = null; }, ms);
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

  function persistSettings() {
    void safeInvoke("save_settings", {
      settings: { notch_style: notchStyle, dnd } satisfies UserSettings,
    });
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
    micApps = snap.privacy.mic_apps;
    camApps = snap.privacy.cam_apps;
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
    if (trackChanged && !hovered && !dnd) {
      const label = snap.media.artist && snap.media.artist !== "Unknown Artist"
        ? `${snap.media.title} — ${snap.media.artist}`
        : snap.media.title;
      showBanner(label, 2600, "media", "#fab387");
    }
  }

  async function setExpanded(next: boolean) {
    if (hovered === next) return;
    hovered = next;
    try {
      await invoke("set_notch_expanded", { expanded: next });
    } catch {}
  }

  function handleMouseEnter() {
    if (leaveTimer) clearTimeout(leaveTimer);
    if (!dropActive && !bannerText && Date.now() > dropCooldownUntil) void setExpanded(true);
  }

  function handleMouseLeave() {
    if (leaveTimer) clearTimeout(leaveTimer);
    leaveTimer = setTimeout(() => void setExpanded(false), 150);
  }

  function forceCollapse() {
    if (leaveTimer) clearTimeout(leaveTimer);
    void setExpanded(false);
  }

  function handleRightWheel(e: WheelEvent) {
    const isHoriz = Math.abs(e.deltaX) > Math.abs(e.deltaY) || e.shiftKey;
    if (isHoriz && rightPage === 0) {
      e.preventDefault();
      const now = Date.now();
      if (now - lastSwipe < 220) return;
      lastSwipe = now;
      const d = e.shiftKey ? e.deltaY : e.deltaX;
      sysTab = (d > 0 ? Math.min(2, sysTab + 1) : Math.max(0, sysTab - 1)) as 0 | 1 | 2;
      return;
    }
    if (!isHoriz && e.deltaY > 20 && rightPage === 0) rightPage = 1;
    else if (!isHoriz && e.deltaY < -20 && rightPage === 1) rightPage = 0;
  }

  function cycleTimer() {
    if (timerSeconds === 0) timerSeconds = 5 * 60;
    else if (timerSeconds <= 5 * 60) timerSeconds = 15 * 60;
    else if (timerSeconds <= 15 * 60) timerSeconds = 25 * 60;
    else timerSeconds = 0;
  }

  async function handleDrop(e: DragEvent) {
    e.preventDefault();
    dropActive = false;
    dropCooldownUntil = Date.now() + 2000;
    void setExpanded(false);
    // Extract DataTransfer payload synchronously before any await
    const label = await copyDroppedData(e.dataTransfer, (progress) => {
      showBanner(progress, 4000, "clip", "#89b4fa");
    });
    dropCooldownUntil = Date.now() + 900;
    if (label) showBanner(label, 2400, "clip", "#a6e3a1");
  }

  function handleIncomingNotif(payload: NotifPayload) {
    const nowTime = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
    notifications = [
      { id: payload.id, app: payload.app, summary: payload.summary, body: payload.body, time: nowTime },
      ...notifications,
    ].slice(0, 30);
    if (!dnd && !hovered) {
      const preview = payload.summary
        ? payload.body ? `${payload.summary} · ${payload.body}` : payload.summary
        : payload.body;
      showBanner(preview || payload.app, 2800, "bell", "#f9e2af");
    }
  }

  onMount(() => {
    updateClock();
    void safeInvoke<UserSettings>("get_settings").then((saved) => {
      if (!saved) return;
      notchStyle = saved.notch_style === "theme" ? "theme" : "black";
      dnd = saved.dnd;
    });
    void refreshStats();
    const onKeyDown = (e: KeyboardEvent) => { if (e.key === "Escape") forceCollapse(); };
    const onVisibility = () => { if (document.hidden) forceCollapse(); };
    document.addEventListener("mouseleave", handleMouseLeave);
    document.addEventListener("visibilitychange", onVisibility);
    window.addEventListener("blur", forceCollapse);
    window.addEventListener("keydown", onKeyDown);
    const unlistenLeave = listen("notch://pointer-left", () => handleMouseLeave());
    const unlistenNotif = listen<NotifPayload>("notch://notification", (ev) => handleIncomingNotif(ev.payload));
    let unlistenDrag: Promise<() => void> | null = null;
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
            dropCooldownUntil = Date.now() + 900;
            showBanner(label ?? "File Copied!", 2400, "clip", "#a6e3a1");
          }
        }
      });
    } catch {}
    const cId = setInterval(() => {
      updateClock();
      if (timerSeconds > 0) timerSeconds--;
    }, 1000);
    const sId = setInterval(() => void refreshStats(), 2000);
    const oId = setInterval(() => void pollFastOsd(), 300);
    void pollFastOsd();
    return () => {
      clearInterval(cId);
      clearInterval(sId);
      clearInterval(oId);
      void unlistenLeave.then((fn) => fn());
      void unlistenNotif.then((fn) => fn());
      if (unlistenDrag) void unlistenDrag.then((fn) => fn());
      document.removeEventListener("mouseleave", handleMouseLeave);
      document.removeEventListener("visibilitychange", onVisibility);
      window.removeEventListener("blur", forceCollapse);
      window.removeEventListener("keydown", onKeyDown);
    };
  });
</script>

<main class="stage">
  <div
    role="region"
    aria-label="GarudaNotch"
    onmouseenter={handleMouseEnter}
    onmouseleave={handleMouseLeave}
    onpointerleave={handleMouseLeave}
    ondragover={(e) => { e.preventDefault(); dropActive = true; void setExpanded(false); }}
    ondragleave={() => (dropActive = false)}
    ondrop={handleDrop}
  >
    <NotchShape fill={fillColor} stroke={strokeColor} bottomRadius={hovered ? 20 : 14}>
      {#if dropActive}
        <div class="compact-row"><Icon name="clip" size={12} color="#89b4fa" /> Drop to Copy</div>
      {:else if bannerText}
        <div class="compact-row">
          <Icon name={bannerIcon} size={12} color={bannerColor} />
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
          {#if timerSeconds > 0}<span class="pill-badge timer-badge"><Icon name="timer" size={10} /> {timerText}</span>{/if}
          {#if notifications.length > 0}<span class="pill-badge notif-badge"><Icon name="bell" size={10} /> {notifications.length}</span>{/if}
        </div>
      {:else}
        <div class="dashboard">
          <CalendarCard />

          <div class="right-col" onwheel={handleRightWheel}>
            <header class="panel-header">
              <span>{dateStr} • {timeStr}</span>
              <div class="header-actions">
                <button class="pill-btn icon-inline" onclick={cycleTimer}><Icon name="timer" size={10} /> {timerSeconds > 0 ? timerText : "Timer"}</button>
                <button class="pill-btn icon-inline" onclick={() => { notchStyle = notchStyle === "black" ? "theme" : "black"; persistSettings(); }}><Icon name="palette" size={10} /> {notchStyle}</button>
              </div>
            </header>

            {#if rightPage === 0}
              <nav class="tabs">
                <button class:active={sysTab === 0} onclick={() => (sysTab = 0)}>
                  <Icon name="system" size={12} />{#if sysTab === 0}<span>System & Media</span>{/if}
                </button>
                <button class:active={sysTab === 1} onclick={() => (sysTab = 1)}>
                  <Icon name="actions" size={12} />{#if sysTab === 1}<span>Action Center</span>{/if}
                </button>
                <button class:active={sysTab === 2} onclick={() => (sysTab = 2)}>
                  <Icon name="privacy" size={12} />{#if sysTab === 2}<span>Privacy</span>{/if}
                </button>
              </nav>

              <div class="carousel-viewport">
                <div class="carousel-track" style:transform={`translateX(-${sysTab * (100 / 3)}%)`}>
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
                      {mediaTitle}
                      {mediaArtist}
                      {mediaArt}
                      {mediaPlaying}
                      {mediaProgress}
                      batteryPercent={stats.battery_percent}
                      batteryStatus={stats.battery_status}
                      onToggleMute={() => { muted = !muted; void safeInvoke("toggle_mute"); }}
                      onVolumeChange={(v) => { volume = v; void safeInvoke("set_volume", { volume: v }); }}
                      onToggleBt={() => { const next = !btOn; btOn = next; void safeInvoke("toggle_bluetooth", { enable: next }); }}
                      onMediaPlayPause={() => { mediaPlaying = !mediaPlaying; void safeInvoke("media_action", { action: "play-pause" }); }}
                      onMediaPrev={() => { mediaProgress = 0; void safeInvoke("media_action", { action: "prev" }); }}
                      onMediaNext={() => { mediaProgress = 0; void safeInvoke("media_action", { action: "next" }); }}
                      onSeek={(r) => { mediaProgress = r; void safeInvoke("media_seek", { ratio: r }); }}
                    />
                  </div>
                  <div class="slide">
                    <ActionsTab
                      {volume}
                      {muted}
                      {brightness}
                      {powerProfile}
                      {caffeine}
                      {darkMode}
                      onVolumeChange={(v) => { volume = v; void safeInvoke("set_volume", { volume: v }); }}
                      onToggleMute={() => { muted = !muted; void safeInvoke("toggle_mute"); }}
                      onBrightnessChange={(b) => { const safe = Math.max(5, b); brightness = safe; void safeInvoke("set_brightness", { brightness: safe }); }}
                      onCyclePower={async () => {
                        const next = await safeInvoke<"balanced" | "performance" | "power-saver">("cycle_power_profile", { current: powerProfile });
                        if (next) powerProfile = next;
                      }}
                      onToggleCaffeine={async () => {
                        const next = await safeInvoke<boolean>("toggle_caffeine");
                        caffeine = next ?? !caffeine;
                      }}
                      onToggleDark={() => { darkMode = !darkMode; void safeInvoke("toggle_dark_mode", { dark: darkMode }); }}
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
                </div>
              </div>
            {:else}
              <NotificationsPage
                items={notifications}
                {dnd}
                onToggleDnd={() => { dnd = !dnd; persistSettings(); }}
                onClearAll={() => (notifications = [])}
                onRemove={(id) => (notifications = notifications.filter((n) => n.id !== id))}
                onActivate={(item) => { notifications = notifications.filter((n) => n.id !== item.id); void setExpanded(false); }}
              />
            {/if}
          </div>

          <div class="page-dots">
            <button class:active={rightPage === 0} onclick={() => (rightPage = 0)} aria-label="System page"></button>
            <button class:active={rightPage === 1} onclick={() => (rightPage = 1)} aria-label="Notifications page"></button>
          </div>
        </div>
      {/if}
    </NotchShape>
  </div>
</main>

<style>
  :global(html, body) {
    margin: 0; padding: 0; background: transparent; overflow: hidden; cursor: default;
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace; color: #eae2d4; user-select: none;
  }
  .stage { width: 100vw; display: flex; justify-content: center; align-items: flex-start; }
  .compact-row { display: flex; gap: 8px; align-items: center; justify-content: center; font-size: 12px; font-weight: 700; line-height: 20px; min-width: 56px; animation: fadeIn 150ms ease-out; }
  .osd-bar { width: 72px; height: 5px; background: rgba(255, 255, 255, 0.2); border-radius: 999px; overflow: hidden; }
  .osd-fill { height: 100%; border-radius: 999px; transition: width 120ms ease-out; }
  .osd-text { max-width: 240px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .pill-badge {
    display: inline-flex; align-items: center; gap: 3px;
    padding: 1px 6px; border-radius: 999px; font-size: 10px; line-height: 14px; font-weight: 700;
  }
  .timer-badge { background: rgba(137, 180, 250, 0.16); border: 1px solid rgba(137, 180, 250, 0.28); color: #89b4fa; }
  .notif-badge { background: rgba(249, 226, 175, 0.16); border: 1px solid rgba(249, 226, 175, 0.28); color: #f9e2af; }
  .icon-inline { display: inline-flex; align-items: center; gap: 4px; }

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
  .header-actions { display: flex; gap: 6px; }
  .pill-btn { background: rgba(255, 255, 255, 0.1); border: none; padding: 2px 8px; border-radius: 999px; color: #eae2d4; font: inherit; font-size: 10px; text-transform: capitalize; cursor: pointer; }
  .pill-btn:hover { background: rgba(255, 255, 255, 0.18); }

  .tabs { display: flex; gap: 6px; }
  .tabs button { display: flex; align-items: center; gap: 5px; background: transparent; border: none; color: #9e9689; padding: 4px 10px; border-radius: 999px; cursor: pointer; font: inherit; font-size: 11px; transition: background 140ms, color 140ms; }
  .tabs button:hover { background: rgba(255, 255, 255, 0.1); }
  .tabs button.active { background: rgba(199, 197, 211, 0.22); color: #c7c5d3; font-weight: 700; }

  .carousel-viewport { flex: 1; overflow: hidden; min-width: 0; }
  .carousel-track { display: flex; width: 300%; height: 100%; transition: transform 200ms cubic-bezier(0.22, 1, 0.36, 1); }
  .slide { width: calc(100% / 3); min-width: 0; flex-shrink: 0; overflow: hidden; }

  .page-dots { display: flex; flex-direction: column; justify-content: center; gap: 6px; }
  .page-dots button { width: 6px; height: 6px; padding: 0; border: none; border-radius: 999px; background: rgba(255, 255, 255, 0.25); cursor: pointer; transition: height 180ms, background 150ms; }
  .page-dots button.active { height: 14px; background: #c7c5d3; }

</style>
