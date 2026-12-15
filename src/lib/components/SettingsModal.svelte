<script lang="ts">
  import { onMount } from "svelte";
  import { safeInvoke, type UserSettings } from "../ipc";
  import type { IconName } from "../icons/paths";
  import Icon from "./Icon.svelte";
  import Slider from "./Slider.svelte";

  interface Props {
    settings: UserSettings;
    standalone?: boolean;
    onUpdate: (next: UserSettings) => void;
    onClose: () => void;
  }

  let { settings, standalone = false, onUpdate, onClose }: Props = $props();

  type TabId = "appearance" | "behavior" | "notifications" | "system" | "about";
  const TABS: { id: TabId; label: string; icon: IconName }[] = [
    { id: "appearance", label: "Appearance", icon: "palette" },
    { id: "behavior", label: "Behavior", icon: "actions" },
    { id: "notifications", label: "Notifications", icon: "bell" },
    { id: "system", label: "System", icon: "cpu" },
    { id: "about", label: "About", icon: "privacy" },
  ];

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

  onMount(() => {
    void safeInvoke<string[]>("list_monitors").then((list) => {
      if (list && list.length > 0) monitors = list;
    });
  });
</script>

{#snippet dialogBody()}
  <section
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
        <span class="dot"></span>
        <span>GarudaNotch</span>
      </div>
      <nav class="nav">
        {#each TABS as tab (tab.id)}
          <button class:active={activeTab === tab.id} onclick={() => (activeTab = tab.id)}>
            <Icon name={tab.icon} size={13} />
            <span>{tab.label}</span>
          </button>
        {/each}
      </nav>
      <div class="mock-note">{standalone ? "Live Settings" : "Preview Mode"}</div>
    </aside>

    <div class="content">
      <header class="content-head" data-tauri-drag-region>
        <h2>{TABS.find((t) => t.id === activeTab)?.label}</h2>
        <button class="close-btn" onclick={onClose} aria-label="Close settings">
          <Icon name="close" size={13} />
        </button>
      </header>

      <div class="body">
        {#if activeTab === "appearance"}
          <div class="group-label">Style Mode</div>
          <div class="cards-2">
            <button class="choice-card" class:selected={settings.notch_style === "black"} onclick={() => patch({ notch_style: "black" })}>
              <div class="swatch black"></div>
              <div>
                <div class="c-title">Black (OLED)</div>
                <div class="c-sub">Pure #000000 notch</div>
              </div>
            </button>
            <button class="choice-card" class:selected={settings.notch_style === "theme"} onclick={() => patch({ notch_style: "theme" })}>
              <div class="swatch theme"></div>
              <div>
                <div class="c-title">Theme</div>
                <div class="c-sub">Accent rim & surface</div>
              </div>
            </button>
          </div>

          <div class="group-label">Animation Feel</div>
          <div class="seg-row">
            {#each ["snappy", "balanced", "smooth"] as sp}
              <button class:selected={settings.anim_speed === sp} onclick={() => patch({ anim_speed: sp as UserSettings["anim_speed"] })}>{sp}</button>
            {/each}
          </div>

          <div class="group-label">Notch Width</div>
          <div class="seg-row">
            {#each ["compact", "standard", "wide"] as w}
              <button class:selected={settings.notch_scale === w} onclick={() => patch({ notch_scale: w as UserSettings["notch_scale"] })}>{w}</button>
            {/each}
          </div>

        {:else if activeTab === "behavior"}
          <div class="field">
            <div class="row-between"><span>Hover Intent Delay</span><span class="val">{settings.hover_delay_ms}ms</span></div>
            <Slider value={settings.hover_delay_ms} min={0} max={300} step={10} onChange={(v) => patch({ hover_delay_ms: v })} ariaLabel="Hover delay" />
          </div>
          <div class="field">
            <div class="row-between"><span>OSD Banner Duration</span><span class="val">{(settings.osd_duration_ms / 1000).toFixed(1)}s</span></div>
            <Slider value={settings.osd_duration_ms} min={800} max={4000} step={100} gradient="linear-gradient(90deg, #89b4fa, #94e2d5)" onChange={(v) => patch({ osd_duration_ms: v })} ariaLabel="Banner duration" />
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
            <div class="about-title">GarudaNotch v0.1.0</div>
            <div class="about-sub">Cross-platform living notch built with Tauri v2, Rust, and Svelte 5.</div>
            <div class="about-meta">Repository: github.com/garudabase/garuda-notch</div>
          </div>
        {/if}
      </div>
    </div>
  </section>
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
    animation: modalIn 180ms cubic-bezier(0.22, 1, 0.36, 1);
  }
  .modal.standalone { width: 100%; max-width: none; height: 100%; box-shadow: none; }
  @keyframes modalIn { from { opacity: 0; transform: scale(0.96) translateY(8px); } to { opacity: 1; transform: scale(1) translateY(0); } }

  .sidebar {
    width: 168px; flex-shrink: 0; padding: 14px 10px;
    background: rgba(255, 255, 255, 0.03); border-right: 1px solid rgba(255, 255, 255, 0.08);
    display: flex; flex-direction: column; gap: 12px;
  }
  .brand { display: flex; align-items: center; gap: 8px; padding: 2px 8px; font-size: 12px; font-weight: 700; cursor: grab; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: linear-gradient(135deg, #89b4fa, #cba6f7); }
  .nav { display: flex; flex-direction: column; gap: 4px; flex: 1; }
  .nav button {
    display: flex; align-items: center; gap: 8px; padding: 8px 10px; border: none; border-radius: 9px;
    background: transparent; color: #9e9689; font: inherit; font-size: 11px; font-weight: 600;
    cursor: pointer; text-align: left; transition: background 120ms, color 120ms;
  }
  .nav button:hover { background: rgba(255, 255, 255, 0.08); color: #eae2d4; }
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
  }
  .close-btn:hover { background: rgba(243, 139, 168, 0.22); color: #f38ba8; }

  .body { flex: 1; padding: 14px 18px; overflow-y: auto; display: flex; flex-direction: column; gap: 11px; font-size: 11px; }
  .group-label { font-size: 10px; font-weight: 700; color: #9e9689; text-transform: uppercase; letter-spacing: 0.4px; margin-top: 2px; }
  .cards-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .choice-card {
    display: flex; align-items: center; gap: 10px; padding: 10px; border-radius: 10px; text-align: left;
    background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.1);
    color: inherit; font: inherit; cursor: pointer;
  }
  .choice-card.selected { border-color: #89b4fa; background: rgba(137, 180, 250, 0.12); }
  .swatch { width: 22px; height: 22px; border-radius: 6px; border: 1px solid rgba(255, 255, 255, 0.2); flex-shrink: 0; }
  .swatch.black { background: #000000; }
  .swatch.theme { background: linear-gradient(135deg, #1e1e2e, #cba6f7); }
  .c-title { font-size: 11px; font-weight: 700; }
  .c-sub { font-size: 9px; color: #9e9689; margin-top: 2px; }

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
  .path-box { padding: 7px 10px; border-radius: 7px; background: rgba(0, 0, 0, 0.35); color: #9e9689; font-size: 10px; }
  .about-card { padding: 14px; border-radius: 10px; background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.08); display: flex; flex-direction: column; gap: 6px; }
  .about-title { font-size: 13px; font-weight: 700; color: #89b4fa; }
  .about-sub { font-size: 11px; color: #eae2d4; line-height: 1.45; }
  .about-meta { font-size: 10px; color: #9e9689; margin-top: 4px; }
</style>
