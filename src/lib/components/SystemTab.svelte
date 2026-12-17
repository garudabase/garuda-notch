<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
  import AudioMixerPanel from "./AudioMixerPanel.svelte";
  import NetworkPicker from "./NetworkPicker.svelte";
  import Slider from "./Slider.svelte";
  import StatsDetail from "./StatsDetail.svelte";
  import { t, type I18nKey, type Lang } from "../i18n";

  interface Props {
    cpuPercent: number;
    cpuTemp: number;
    cpuName: string;
    ramText: string;
    diskText: string;
    wifiSsid: string;
    netSpeed: string;
    btOn: boolean;
    btDevice: string;
    volume: number;
    muted: boolean;
    brightness: number;
    mediaTitle: string;
    mediaArtist: string;
    mediaArt?: string;
    mediaPlaying: boolean;
    mediaProgress: number;
    batteryPercent: number;
    batteryStatus: string;
    powerProfile: "balanced" | "performance" | "power-saver";
    lang?: Lang;
    onToggleMute: () => void;
    onVolumeChange: (v: number) => void;
    onBrightnessChange: (b: number) => void;
    onCyclePower: () => void;
    onToggleBt: () => void;
    onMediaPlayPause: () => void;
    onMediaPrev: () => void;
    onMediaNext: () => void;
    onSeek: (ratio: number) => void;
    onRefresh?: () => void;
  }

  let {
    cpuPercent, cpuTemp, cpuName, ramText, diskText, wifiSsid, netSpeed,
    btOn, btDevice, volume, muted, brightness, mediaTitle, mediaArtist, mediaArt = "", mediaPlaying,
    mediaProgress, batteryPercent, batteryStatus, powerProfile, lang = "en",
    onToggleMute, onVolumeChange, onBrightnessChange, onCyclePower, onToggleBt, onMediaPlayPause, onMediaPrev, onMediaNext, onSeek, onRefresh = () => {},
  }: Props = $props();
  const tr = (k: I18nKey) => t(lang, k);

  let pickerMode = $state<"wifi" | "bt" | null>(null);
  let mediaFocus = $state(false);
  let statDetailOpen = $state(false);
  let audioMixerOpen = $state(false);

  onMount(() => {
    const onSub = (e: Event) => {
      if ((e as CustomEvent<string>).detail === "mixer") {
        pickerMode = null;
        mediaFocus = false;
        statDetailOpen = false;
        audioMixerOpen = true;
      }
    };
    window.addEventListener("garuda-notch:open-subview", onSub);
    return () => window.removeEventListener("garuda-notch:open-subview", onSub);
  });

  const ramPct = $derived(ramText.match(/(\d+%)/)?.[1] ?? "");
  const diskPct = $derived(diskText.match(/(\d+%)/)?.[1] ?? "");
  const ramSub = $derived(ramText.replace(/\s*\(\d+%\)/, ""));
  const diskSub = $derived(diskText.replace(/\s*\(\d+%\)/, ""));

  function marqueeOnHover(node: HTMLElement) {
    const card = node.closest(".card") ?? node;
    const enter = () => {
      const diff = node.scrollWidth - node.clientWidth;
      if (diff > 2) {
        node.style.setProperty("--mq-dist", `-${diff + 6}px`);
        node.style.setProperty("--mq-dur", `${Math.max(2.4, diff * 0.032)}s`);
        node.classList.add("mq-run");
      }
    };
    const leave = () => node.classList.remove("mq-run");
    card.addEventListener("pointerenter", enter);
    card.addEventListener("pointerleave", leave);
    return {
      destroy() {
        card.removeEventListener("pointerenter", enter);
        card.removeEventListener("pointerleave", leave);
      },
    };
  }
</script>

{#if pickerMode}
  <NetworkPicker
    mode={pickerMode}
    wifiOn={wifiSsid !== "Disconnected"}
    {btOn}
    {netSpeed}
    {lang}
    onBack={() => (pickerMode = null)}
    onToggleBtPower={onToggleBt}
    {onRefresh}
  />
{:else if mediaFocus}
  <div class="focus-wrap">
    {#if mediaArt}
      <img class="bg-art" src={mediaArt} alt="" aria-hidden="true" />
      <div class="bg-scrim" aria-hidden="true"></div>
    {/if}
    <div class="focus-head">
      <button class="back-btn" onclick={() => (mediaFocus = false)}>
        <Icon name="back" size={12} /> {tr("sys.nowPlaying")}
      </button>
      <div class="focus-status">
        {#if mediaPlaying}
          <span class="focus-eq" aria-hidden="true"><i></i><i></i><i></i><i></i></span>
          <span>{tr("sys.playing")}</span>
        {:else}
          <span>{tr("sys.paused")}</span>
        {/if}
      </div>
    </div>
    <div class="focus-body">
      <div class="focus-art">
        {#if mediaArt}
          <img class="art-img" src={mediaArt} alt="" />
        {:else}
          <Icon name="media" size={30} color="#11111b" />
        {/if}
      </div>
      <div class="focus-info">
        <div class="focus-title">{mediaTitle}</div>
        <div class="focus-artist">{mediaArtist}</div>
        <div class="focus-bar-row">
          <div class="focus-ctrls">
            <button onclick={onMediaPrev} aria-label="Previous"><Icon name="prev" size={13} /></button>
            <button class="play-pill" onclick={onMediaPlayPause} aria-label="Play or pause">
              <Icon name={mediaPlaying ? "pause" : "play"} size={14} />
            </button>
            <button onclick={onMediaNext} aria-label="Next"><Icon name="next" size={13} /></button>
          </div>
          <div class="focus-vol">
            <button class="vol-ico" onclick={onToggleMute} aria-label="Toggle mute">
              <Icon name={muted ? "muted" : "volume"} size={12} color="#f5c2e7" />
            </button>
            <div class="vol-track">
              <Slider
                value={volume}
                ariaLabel="Volume"
                gradient="linear-gradient(90deg, #f5c2e7, #cba6f7)"
                glow="rgba(203, 166, 247, 0.5)"
                onChange={onVolumeChange}
              />
            </div>
            <span class="vol-pct">{volume}%</span>
          </div>
        </div>
      </div>
    </div>
    <Slider
      value={Math.round(mediaProgress * 100)}
      ariaLabel="Media seek"
      gradient="linear-gradient(90deg, #f38ba8, #fab387)"
      glow="rgba(250, 179, 135, 0.5)"
      onChange={(v) => onSeek(v / 100)}
    />
  </div>
{:else if statDetailOpen}
  <StatsDetail
    {cpuPercent}
    {cpuTemp}
    {cpuName}
    {ramText}
    {diskText}
    {lang}
    onClose={() => (statDetailOpen = false)}
  />
{:else if audioMixerOpen}
  <AudioMixerPanel {lang} onBack={() => (audioMixerOpen = false)} />
{:else}
<div class="sys-wrap">
  <div class="grid-3">
    <button type="button" class="card clickable stats-card" onclick={() => (statDetailOpen = true)} title="Open System Monitor">
      <div class="stat-col">
        <div class="title cpu-t icon-row"><Icon name="cpu" size={11} /> CPU {cpuPercent}%</div>
        <div class="mq-clip"><div class="sub" use:marqueeOnHover>{cpuTemp > 0 ? `${cpuTemp}° · ` : ""}{cpuName}</div></div>
      </div>
      <div class="stat-sep"></div>
      <div class="stat-col">
        <div class="title ram-t icon-row"><Icon name="ram" size={11} /> RAM {ramPct}</div>
        <div class="sub">{ramSub}</div>
      </div>
      <div class="stat-sep"></div>
      <div class="stat-col">
        <div class="title disk-t icon-row"><Icon name="storage" size={11} /> Disk {diskPct}</div>
        <div class="sub">{diskSub}</div>
      </div>
    </button>

    <div class="card av-card">
      <div class="v-col">
        <button type="button" class="v-pct-btn" onclick={() => (audioMixerOpen = true)} title={tr("act.mixerTitle")}>
          {volume}%
        </button>
        <div class="v-track">
          <Slider
            vertical={true}
            value={volume}
            ariaLabel="Volume"
            gradient="linear-gradient(0deg, #f5c2e7, #cba6f7)"
            glow="rgba(203, 166, 247, 0.5)"
            onChange={onVolumeChange}
          />
        </div>
        <button class="v-ico" onclick={onToggleMute} title={muted ? "Unmute" : "Mute"} aria-label="Toggle mute">
          <Icon name={muted ? "muted" : "volume"} size={12} color="#f5c2e7" />
        </button>
      </div>
      <div class="v-col">
        <span class="v-pct">{brightness}%</span>
        <div class="v-track">
          <Slider
            vertical={true}
            value={brightness}
            min={5}
            max={100}
            ariaLabel="Brightness"
            gradient="linear-gradient(0deg, #f9e2af, #fab387)"
            glow="rgba(249, 226, 175, 0.5)"
            onChange={onBrightnessChange}
          />
        </div>
        <span class="v-ico" title="Brightness">
          <Icon name="brightness" size={12} color="#f9e2af" />
        </span>
      </div>
    </div>

    <button class="card clickable wifi-card" onclick={() => (pickerMode = "wifi")}>
      <div class="title wifi-t icon-row"><Icon name="wifi" size={12} /> {wifiSsid}</div>
      <div class="sub">{netSpeed || "Disconnected"}</div>
    </button>

    <button class="card clickable bt-card" onclick={() => (pickerMode = "bt")}>
      <div class="title bt-t icon-row" class:accent={btOn}><Icon name="bluetooth" size={12} /> Bluetooth</div>
      <div class="sub">{!btOn ? "Off" : btDevice || "On"}</div>
    </button>
  </div>

  <div class="bottom-row">
    <div class="card media-card">
      {#if mediaArt}
        <img class="bg-art" src={mediaArt} alt="" aria-hidden="true" />
        <div class="bg-scrim" aria-hidden="true"></div>
      {/if}
      <div class="media-top">
        <button type="button" class="art art-btn" title="Expand Now Playing" onclick={() => (mediaFocus = true)}>
          {#if mediaArt}
            <img class="art-img" src={mediaArt} alt="" />
          {:else}
            <Icon name="media" size={14} color="#11111b" />
          {/if}
        </button>
        <div class="media-meta">
          <div class="mq-clip"><div class="title" use:marqueeOnHover>{mediaTitle}</div></div>
          <div class="mq-clip"><div class="sub" use:marqueeOnHover>{mediaArtist}</div></div>
        </div>
        <div class="controls">
          <button onclick={onMediaPrev} aria-label="Previous"><Icon name="prev" size={11} /></button>
          <button onclick={onMediaPlayPause} aria-label="Play or pause"><Icon name={mediaPlaying ? "pause" : "play"} size={12} /></button>
          <button onclick={onMediaNext} aria-label="Next"><Icon name="next" size={11} /></button>
        </div>
      </div>
      <Slider
        value={Math.round(mediaProgress * 100)}
        ariaLabel="Media seek"
        gradient="linear-gradient(90deg, #f38ba8, #fab387)"
        glow="rgba(250, 179, 135, 0.45)"
        onChange={(v) => onSeek(v / 100)}
      />
    </div>

    <button type="button" class="card clickable bat-card" onclick={onCyclePower} title="Click to switch power profile">
      <div class="bat-top">
        <span class="title icon-row" class:good={batteryStatus === "Charging" || batteryPercent > 20} class:low={batteryPercent <= 20}>
          <Icon name="battery" size={12} /> {batteryPercent}%
        </span>
        <span class="pwr-pill" class:perf={powerProfile === "performance"} class:saver={powerProfile === "power-saver"}>
          {powerProfile === "performance" ? "Perf" : powerProfile === "power-saver" ? "Saver" : "Balanced"}
        </span>
      </div>
      <div class="sub">{batteryStatus}</div>
      <div class="bat-bar">
        <div
          class="bat-fill"
          class:mid={batteryPercent <= 40 && batteryPercent > 20}
          class:low={batteryPercent <= 20}
          style:width={`${Math.max(4, Math.min(100, batteryPercent))}%`}
        ></div>
      </div>
    </button>
  </div>
</div>
{/if}

<style>
  .sys-wrap { display: flex; flex-direction: column; gap: 8px; width: 100%; min-width: 0; }
  .grid-3 { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) 84px; gap: 7px; width: 100%; }
  .bottom-row { display: grid; grid-template-columns: minmax(0, 2fr) minmax(0, 1fr); gap: 7px; width: 100%; }

  .card {
    min-width: 0;
    overflow: hidden;
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 10px;
    padding: 8px 10px;
    text-align: left;
    color: inherit;
    font: inherit;
  }

  .clickable { cursor: pointer; transition: transform 170ms cubic-bezier(0.34, 1.56, 0.64, 1), background 120ms; }
  .clickable:hover { background: rgba(255, 255, 255, 0.14); transform: translateY(-1px); }
  .clickable:active { transform: scale(0.96); }

  .title { font-size: 11px; font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .icon-row { display: inline-flex; align-items: center; gap: 5px; }
  .cpu-t { color: #89b4fa; font-size: 10.5px; gap: 4px; }
  .ram-t { color: #cba6f7; }
  .disk-t { color: #fab387; }
  .wifi-t { color: #94e2d5; }
  .bt-t.accent { color: #74c7ec; }
  .stats-card {
    grid-column: span 2;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
  }
  .stat-col { flex: 1; min-width: 0; }
  .stat-sep { width: 1px; height: 24px; background: rgba(255, 255, 255, 0.08); flex-shrink: 0; }

  .av-card {
    grid-column: 3;
    grid-row: 1 / 3;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 2px;
    padding: 7px 6px;
  }
  .v-col { display: flex; flex-direction: column; align-items: center; justify-content: space-between; gap: 5px; height: 100%; min-height: 0; }
  .v-pct { font-size: 9px; font-weight: 700; color: #9e9689; line-height: 1; }
  .v-pct-btn {
    background: rgba(203, 166, 247, 0.14); border: 1px solid rgba(203, 166, 247, 0.28);
    border-radius: 999px; padding: 1px 5px; color: #cba6f7;
    font: inherit; font-size: 8.5px; font-weight: 700; font-variant-numeric: tabular-nums; line-height: 1.2;
    cursor: pointer; transition: background 120ms;
  }
  .v-pct-btn:hover { background: rgba(203, 166, 247, 0.28); }
  .v-track { flex: 1; min-height: 44px; display: flex; align-items: stretch; justify-content: center; }
  .v-ico { background: none; border: none; padding: 0; cursor: pointer; display: inline-flex; align-items: center; justify-content: center; }
  .title.good { color: #a6e3a1; }
  .title.low { color: #f38ba8; }
  .sub { font-size: 9px; color: #9e9689; margin-top: 2px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .bat-card { display: flex; flex-direction: column; justify-content: space-between; gap: 4px; padding: 7px 9px; }
  .bat-top { display: flex; align-items: center; justify-content: space-between; gap: 4px; }
  .pwr-pill {
    font-size: 8.5px; font-weight: 700; padding: 2px 6px; border-radius: 999px; line-height: 1.1;
    background: rgba(137, 180, 250, 0.16); color: #89b4fa; flex-shrink: 0;
  }
  .pwr-pill.perf { background: rgba(243, 139, 168, 0.18); color: #f38ba8; }
  .pwr-pill.saver { background: rgba(166, 227, 161, 0.18); color: #a6e3a1; }
  .bat-bar { width: 100%; height: 4px; border-radius: 999px; background: rgba(255, 255, 255, 0.12); overflow: hidden; }
  .bat-fill { height: 100%; border-radius: 999px; background: linear-gradient(90deg, #94e2d5, #a6e3a1); transition: width 220ms ease; }
  .bat-fill.mid { background: linear-gradient(90deg, #f9e2af, #fab387); }
  .bat-fill.low { background: linear-gradient(90deg, #f38ba8, #eba0ac); }

  .media-card { position: relative; overflow: hidden; display: flex; flex-direction: column; gap: 6px; padding: 7px 10px; }
  .media-card > :not(.bg-art):not(.bg-scrim) { position: relative; z-index: 1; }
  .bg-art {
    position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover;
    filter: blur(20px) saturate(1.55) brightness(0.46); transform: scale(1.28);
    pointer-events: none; z-index: 0;
  }
  .bg-scrim {
    position: absolute; inset: 0; pointer-events: none; z-index: 0;
    background: linear-gradient(135deg, rgba(14, 14, 18, 0.35), rgba(14, 14, 18, 0.62));
  }
  .media-top { display: flex; align-items: center; gap: 8px; }
  .art { width: 28px; height: 28px; border-radius: 6px; background: linear-gradient(135deg, #f38ba8, #fab387, #89b4fa); color: #11111b; font-weight: 700; display: flex; align-items: center; justify-content: center; font-size: 13px; flex-shrink: 0; overflow: hidden; }
  .art-btn { border: none; padding: 0; cursor: pointer; transition: transform 180ms cubic-bezier(0.34, 1.56, 0.64, 1); }
  .art-btn:hover { transform: scale(1.08); }
  .art-btn:active { transform: scale(0.92); }
  .art-img { width: 100%; height: 100%; object-fit: cover; display: block; }

  .focus-wrap {
    position: relative; overflow: hidden;
    display: flex; flex-direction: column; justify-content: space-between; height: 100%; box-sizing: border-box;
    padding: 10px 12px; gap: 10px; border-radius: 12px;
    background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.08);
    transform-origin: 24% 85%;
    animation: musicExpand 280ms cubic-bezier(0.32, 1.24, 0.58, 1);
  }
  .focus-wrap > :not(.bg-art):not(.bg-scrim) { position: relative; z-index: 1; }
  @keyframes musicExpand {
    from { opacity: 0; filter: blur(6px); transform: scale(0.84) translateY(8px); }
    to { opacity: 1; filter: blur(0); transform: scale(1) translateY(0); }
  }
  @keyframes artPop {
    from { opacity: 0; transform: scale(0.68) rotate(-4deg); }
    to { opacity: 1; transform: scale(1) rotate(0deg); }
  }
  .focus-head { display: flex; justify-content: space-between; align-items: center; }
  .focus-status { display: inline-flex; align-items: center; gap: 6px; font-size: 9px; font-weight: 700; color: #9e9689; background: rgba(255, 255, 255, 0.08); padding: 2px 8px; border-radius: 999px; }
  .back-btn {
    display: inline-flex; align-items: center; gap: 5px; background: none; border: none; padding: 0;
    color: #eae2d4; font: inherit; font-size: 11px; font-weight: 700; cursor: pointer;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), color 120ms;
  }
  .back-btn:hover { transform: translateX(-2px); color: #f5c2e7; }
  .back-btn:active { transform: scale(0.94); }
  .focus-eq { display: inline-flex; align-items: flex-end; gap: 2px; height: 10px; }
  .focus-eq i { width: 2px; height: 9px; border-radius: 2px; background: #f5c2e7; transform-origin: bottom; animation: fq 0.7s ease-in-out infinite alternate; }
  .focus-eq i:nth-child(2) { animation-delay: 0.18s; }
  .focus-eq i:nth-child(3) { animation-delay: 0.36s; }
  .focus-eq i:nth-child(4) { animation-delay: 0.52s; }
  @keyframes fq { from { transform: scaleY(0.28); } to { transform: scaleY(1); } }
  .focus-body { display: flex; align-items: center; gap: 14px; flex: 1; min-height: 0; }
  .focus-art {
    width: 84px; height: 84px; border-radius: 14px;
    background: linear-gradient(135deg, #f38ba8, #fab387, #89b4fa);
    display: flex; align-items: center; justify-content: center; overflow: hidden; flex-shrink: 0;
    box-shadow: 0 8px 22px rgba(0, 0, 0, 0.45);
    animation: artPop 320ms cubic-bezier(0.34, 1.45, 0.64, 1);
  }
  .focus-info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 5px; }
  .focus-title { font-size: 13px; font-weight: 700; color: #eae2d4; line-height: 1.3; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .focus-artist { font-size: 10px; color: #9e9689; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .focus-bar-row { display: flex; align-items: center; justify-content: space-between; gap: 10px; margin-top: 4px; }
  .focus-ctrls { display: flex; align-items: center; gap: 6px; }
  .focus-ctrls button {
    background: rgba(255, 255, 255, 0.08); border: none; border-radius: 8px; color: #eae2d4;
    width: 28px; height: 28px; display: inline-flex; align-items: center; justify-content: center; cursor: pointer;
    transition: transform 160ms cubic-bezier(0.34, 1.56, 0.64, 1), background 120ms;
  }
  .focus-ctrls button:hover { background: rgba(255, 255, 255, 0.16); transform: scale(1.08); }
  .focus-ctrls button:active { transform: scale(0.9); }
  .focus-ctrls button.play-pill { width: 34px; background: rgba(245, 194, 231, 0.22); color: #f5c2e7; }
  .focus-vol { display: flex; align-items: center; gap: 6px; flex: 1; min-width: 0; max-width: 136px; }
  .vol-ico { background: none; border: none; padding: 0; cursor: pointer; display: inline-flex; flex-shrink: 0; }
  .vol-track { flex: 1; min-width: 0; }
  .vol-pct { font-size: 9px; color: #9e9689; width: 24px; text-align: right; flex-shrink: 0; }
  .media-meta { flex: 1; min-width: 0; overflow: hidden; }
  .mq-clip { overflow: hidden; width: 100%; }
  :global(.mq-run) {
    display: block !important;
    width: max-content !important;
    overflow: visible !important;
    text-overflow: clip !important;
    animation: mqSlide var(--mq-dur, 3s) ease-in-out infinite alternate;
  }
  @keyframes mqSlide {
    0%, 16% { transform: translateX(0); }
    84%, 100% { transform: translateX(var(--mq-dist, -40px)); }
  }
  .controls { display: flex; gap: 4px; }
  .controls button {
    background: none; border: none; color: #eae2d4; cursor: pointer; font-size: 11px; padding: 2px 4px; border-radius: 4px;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), background 120ms;
  }
  .controls button:hover { background: rgba(255, 255, 255, 0.14); transform: scale(1.1); }
  .controls button:active { transform: scale(0.88); }
</style>
