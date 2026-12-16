<script lang="ts">
  import { safeInvoke, type AppAudioStream, type ClipItem } from "../ipc";
  import Icon from "./Icon.svelte";
  import Slider from "./Slider.svelte";
  import { t, type I18nKey, type Lang } from "../i18n";

  interface Props {
    powerProfile: "balanced" | "performance" | "power-saver";
    caffeine: boolean;
    darkMode: boolean;
    dnd: boolean;
    lang?: Lang;
    onCyclePower: () => void;
    onToggleCaffeine: () => void;
    onToggleDark: () => void;
    onToggleDnd: () => void;
    onOpenSettings?: () => void;
    onActionToast: (msg: string) => void;
  }

  let {
    powerProfile, caffeine, darkMode, dnd, lang = "en",
    onCyclePower, onToggleCaffeine, onToggleDark, onToggleDnd, onOpenSettings = () => {}, onActionToast,
  }: Props = $props();
  const tr = (k: I18nKey) => t(lang, k);

  let subView = $state<"main" | "clip" | "mixer">("main");
  let clips = $state<ClipItem[]>([]);
  let clipLoading = $state(false);
  let appStreams = $state<AppAudioStream[]>([
    { id: "1", app: "Spotify", volume: 82, muted: false },
    { id: "2", app: "Firefox", volume: 65, muted: false },
    { id: "3", app: "Discord", volume: 90, muted: false },
  ]);
  let mixerLoading = $state(false);

  const SAMPLE_IMG_THUMB =
    "data:image/svg+xml;utf8," +
    encodeURIComponent(
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 80 80"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#89b4fa"/><stop offset="100%" stop-color="#cba6f7"/></linearGradient></defs><rect width="80" height="80" fill="url(#g)"/><circle cx="28" cy="28" r="8" fill="rgba(255,255,255,0.65)"/><path d="M12 64 34 40l14 14 10-10 12 20Z" fill="rgba(17,17,27,0.45)"/></svg>`,
    );

  const SAMPLE_CLIPS: ClipItem[] = [
    { id: "1", preview: "Image 1920×1080 (482 KiB PNG)", is_binary: true, thumb: SAMPLE_IMG_THUMB },
    { id: "2", preview: "https://github.com/garudabase/garuda-notch", is_binary: false },
    { id: "3", preview: "pnpm tauri build --no-bundle", is_binary: false },
    { id: "4", preview: "Save Your Tears (Remix) — The Weeknd", is_binary: false },
  ];

  async function openClipView() {
    subView = "clip";
    clipLoading = true;
    const minWait = new Promise((r) => setTimeout(r, 200));
    const [res] = await Promise.all([safeInvoke<ClipItem[]>("list_clipboard"), minWait]);
    const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
    clips = res ?? (inTauri ? [] : SAMPLE_CLIPS);
    clipLoading = false;
  }

  async function pickClip(item: ClipItem) {
    const ok = await safeInvoke("activate_clipboard_item", { id: item.id });
    if (ok === null && !item.is_binary) {
      await navigator.clipboard?.writeText(item.preview).catch(() => {});
    }
    subView = "main";
    onActionToast(item.is_binary ? "Image Copied!" : "Copied!");
  }

  async function wipeClips() {
    await safeInvoke("clear_clipboard_history");
    clips = [];
  }

  async function openMixerView() {
    subView = "mixer";
    mixerLoading = true;
    const minWait = new Promise((r) => setTimeout(r, 180));
    const [res] = await Promise.all([safeInvoke<AppAudioStream[]>("list_app_audio"), minWait]);
    if (res) appStreams = res;
    mixerLoading = false;
  }

  function setAppVol(id: string, volume: number) {
    appStreams = appStreams.map((s) => (s.id === id ? { ...s, volume } : s));
    void safeInvoke("set_app_volume", { id, volume });
  }

  function toggleAppMute(id: string) {
    appStreams = appStreams.map((s) => (s.id === id ? { ...s, muted: !s.muted } : s));
    void safeInvoke("toggle_app_mute", { id });
  }
</script>

{#if subView === "main"}
  <div class="actions-wrap">
    <div class="toggles-grid">
      <button class="tile" onclick={onCyclePower}>
        <Icon name="cpu" size={16} color="#89b4fa" />
        <span>{powerProfile === "performance" ? tr("act.perf") : powerProfile === "power-saver" ? tr("act.saver") : tr("act.balanced")}</span>
      </button>
      <button class="tile" class:active={caffeine} onclick={onToggleCaffeine}>
        <Icon name="caffeine" size={16} color={caffeine ? "#cba6f7" : "#eae2d4"} />
        <span>{caffeine ? tr("act.awake") : tr("act.caffeine")}</span>
      </button>
      <button class="tile" onclick={onToggleDark}>
        <Icon name={darkMode ? "moon" : "sun"} size={16} color="#f9e2af" />
        <span>{darkMode ? tr("act.dark") : tr("act.light")}</span>
      </button>
      <button class="tile" onclick={() => onActionToast("Screenshot Saved!")}>
        <Icon name="shot" size={16} color="#94e2d5" />
        <span>{tr("act.shot")}</span>
      </button>
      <button class="tile" onclick={openClipView}>
        <Icon name="clip" size={16} color="#74c7ec" />
        <span>{tr("act.clip")}</span>
      </button>
      <button class="tile" onclick={openMixerView}>
        <Icon name="sliders" size={16} color="#cba6f7" />
        <span>{tr("act.mixer")}</span>
      </button>
      <button class="tile" class:dnd-active={dnd} onclick={onToggleDnd}>
        <Icon name="bell" size={16} color={dnd ? "#f38ba8" : "#f9e2af"} />
        <span>{dnd ? tr("act.dndOn") : tr("act.dnd")}</span>
      </button>
      <button class="tile" onclick={onOpenSettings}>
        <Icon name="settings" size={16} color="#a6e3a1" />
        <span>{tr("act.prefs")}</span>
      </button>
    </div>
  </div>
{:else if subView === "mixer"}
  <div class="sub-wrap">
    <div class="row-between">
      <button class="link-btn icon-row" onclick={() => (subView = "main")}><Icon name="back" size={12} /> {tr("act.mixerTitle")} ({appStreams.length})</button>
    </div>
    <div class="clip-list" onwheel={(e) => e.stopPropagation()}>
      {#if mixerLoading}
        {#each [0, 1, 2] as i (i)}
          <div class="clip-row skel"><span class="sk" style:width={`${[65, 80, 52][i]}%`}></span></div>
        {/each}
      {:else if appStreams.length === 0}
        <div class="empty">{tr("act.noStreams")}</div>
      {:else}
        {#each appStreams as stream (stream.id)}
          <div class="mix-row">
            <div class="mix-top">
              <button class="link-btn icon-row" onclick={() => toggleAppMute(stream.id)}>
                <Icon name={stream.muted ? "muted" : "volume"} size={11} color={stream.muted ? "#f38ba8" : "#cba6f7"} />
                <span>{stream.app}</span>
              </button>
              <span class="mix-pct">{stream.muted ? tr("act.muted") : `${stream.volume}%`}</span>
            </div>
            <Slider
              value={stream.muted ? 0 : stream.volume}
              ariaLabel={`${stream.app} volume`}
              gradient="linear-gradient(90deg, #cba6f7, #89b4fa)"
              glow="rgba(203, 166, 247, 0.45)"
              onChange={(v) => setAppVol(stream.id, v)}
            />
          </div>
        {/each}
      {/if}
    </div>
  </div>
{:else}
  <div class="sub-wrap">
    <div class="row-between">
      <button class="link-btn icon-row" onclick={() => (subView = "main")}><Icon name="back" size={12} /> {tr("act.clipTitle")} ({clips.length})</button>
      {#if clips.length > 0}<button class="mini-btn" onclick={wipeClips}>{tr("act.wipe")}</button>{/if}
    </div>
    <div class="clip-list" onwheel={(e) => e.stopPropagation()}>
      {#if clipLoading}
        {#each [0, 1, 2, 3] as i (i)}
          <div class="clip-row skel">
            <span class="sk" style:width={`${[78, 55, 68, 42][i]}%`}></span>
          </div>
        {/each}
      {:else if clips.length === 0}
        <div class="empty">Clipboard history is empty</div>
      {:else}
        {#each clips as item (item.id)}
          <button class="clip-row" onclick={() => pickClip(item)}>
            {#if item.thumb}
              <img class="clip-thumb" src={item.thumb} alt="" />
            {:else if item.is_binary}
              <span class="img-tag">IMG</span>
            {/if}
            <span class="clip-text">{item.preview}</span>
          </button>
        {/each}
      {/if}
    </div>
  </div>
{/if}

<style>
  .actions-wrap, .sub-wrap { display: flex; flex-direction: column; gap: 7px; height: 100%; }
  .row-between { display: flex; justify-content: space-between; align-items: center; }
  .link-btn { font-size: 11px; font-weight: 700; color: #eae2d4; background: none; border: none; padding: 0; font-family: inherit; cursor: pointer; }
  .icon-row { display: inline-flex; align-items: center; gap: 5px; }

  .toggles-grid { flex: 1; display: grid; grid-template-columns: repeat(4, 1fr); grid-auto-rows: 1fr; gap: 7px; }
  .mix-row {
    display: flex; flex-direction: column; gap: 5px;
    background: rgba(255, 255, 255, 0.07); border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 8px; padding: 7px 9px;
  }
  .mix-top { display: flex; justify-content: space-between; align-items: center; }
  .mix-pct { font-size: 9.5px; color: #9e9689; font-weight: 700; }
  .tile {
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px;
    background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 12px; color: #eae2d4; font: inherit; font-size: 10.5px; font-weight: 700;
    cursor: pointer; transition: background 120ms;
  }
  .tile:hover { background: rgba(255, 255, 255, 0.15); }
  .tile.active { background: rgba(199, 197, 211, 0.24); color: #c7c5d3; }
  .tile.dnd-active { background: rgba(243, 139, 168, 0.2); color: #f38ba8; }

  .mini-btn { background: rgba(243, 139, 168, 0.16); border: none; color: #f38ba8; border-radius: 6px; padding: 2px 7px; font: inherit; font-size: 9px; font-weight: 700; cursor: pointer; }
  .clip-list { display: flex; flex-direction: column; gap: 4px; max-height: 158px; overflow-y: auto; overflow-x: hidden; padding-right: 2px; }
  .clip-row {
    display: flex; align-items: center; gap: 6px; width: 100%; box-sizing: border-box; text-align: left;
    background: rgba(255, 255, 255, 0.07); border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 7px; padding: 6px 8px; color: #eae2d4; font: inherit; font-size: 10px; cursor: pointer;
  }
  .clip-row:hover { background: rgba(255, 255, 255, 0.14); }
  .clip-text { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; flex: 1; }
  .clip-thumb { width: 24px; height: 24px; border-radius: 5px; object-fit: cover; flex-shrink: 0; }
  .img-tag { background: rgba(116, 199, 236, 0.2); color: #74c7ec; font-size: 8px; font-weight: 700; padding: 1px 4px; border-radius: 4px; flex-shrink: 0; }
  .empty { font-size: 10px; color: #9e9689; text-align: center; padding: 28px 0; }
  .clip-row.skel { cursor: default; pointer-events: none; height: 26px; }
  .sk {
    display: block; height: 8px; border-radius: 999px;
    background: linear-gradient(90deg, rgba(255,255,255,0.07) 0%, rgba(255,255,255,0.18) 50%, rgba(255,255,255,0.07) 100%);
    background-size: 200% 100%;
    animation: skShimmer 1.3s linear infinite;
  }
  @keyframes skShimmer { from { background-position: 200% 0; } to { background-position: -200% 0; } }
</style>
