<script lang="ts">
  import Icon from "./Icon.svelte";
  import NetworkPicker from "./NetworkPicker.svelte";
  import Slider from "./Slider.svelte";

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
    mediaTitle: string;
    mediaArtist: string;
    mediaArt?: string;
    mediaPlaying: boolean;
    mediaProgress: number;
    batteryPercent: number;
    batteryStatus: string;
    onToggleMute: () => void;
    onVolumeChange: (v: number) => void;
    onToggleBt: () => void;
    onMediaPlayPause: () => void;
    onMediaPrev: () => void;
    onMediaNext: () => void;
    onSeek: (ratio: number) => void;
    onRefresh?: () => void;
  }

  let {
    cpuPercent, cpuTemp, cpuName, ramText, diskText, wifiSsid, netSpeed,
    btOn, btDevice, volume, muted, mediaTitle, mediaArtist, mediaArt = "", mediaPlaying,
    mediaProgress, batteryPercent, batteryStatus,
    onToggleMute, onVolumeChange, onToggleBt, onMediaPlayPause, onMediaPrev, onMediaNext, onSeek, onRefresh = () => {},
  }: Props = $props();

  let pickerMode = $state<"wifi" | "bt" | null>(null);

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
    onBack={() => (pickerMode = null)}
    onToggleBtPower={onToggleBt}
    {onRefresh}
  />
{:else}
<div class="sys-wrap">
  <div class="grid-3">
    <div class="card cpu-card">
      <div class="title cpu-t icon-row"><Icon name="cpu" size={12} /> CPU: {cpuPercent}%{cpuTemp > 0 ? ` • ${cpuTemp}°` : ""}</div>
      <div class="mq-clip"><div class="sub" use:marqueeOnHover>{cpuName}</div></div>
    </div>

    <div class="card ram-card">
      <div class="title ram-t icon-row"><Icon name="ram" size={12} /> RAM</div>
      <div class="sub">{ramText}</div>
    </div>

    <div class="card disk-card">
      <div class="title disk-t icon-row"><Icon name="storage" size={12} /> Storage</div>
      <div class="sub">{diskText}</div>
    </div>

    <button class="card clickable wifi-card" onclick={() => (pickerMode = "wifi")}>
      <div class="title wifi-t icon-row"><Icon name="wifi" size={12} /> {wifiSsid}</div>
      <div class="sub">{netSpeed || "Tap for networks"}</div>
    </button>

    <button class="card clickable bt-card" onclick={() => (pickerMode = "bt")}>
      <div class="title bt-t icon-row" class:accent={btOn}><Icon name="bluetooth" size={12} /> Bluetooth</div>
      <div class="sub">{!btOn ? "Off • Tap" : btDevice || "On • Tap"}</div>
    </button>

    <div class="card vol-card">
      <div class="row-between">
        <button class="link-btn vol-t icon-row" onclick={onToggleMute}><Icon name={muted ? "muted" : "volume"} size={12} /> {muted ? "Muted" : "Volume"}</button>
        <span class="pct">{volume}%</span>
      </div>
      <Slider
        value={volume}
        ariaLabel="Volume"
        gradient="linear-gradient(90deg, #f5c2e7, #cba6f7)"
        glow="rgba(203, 166, 247, 0.5)"
        onChange={onVolumeChange}
      />
    </div>
  </div>

  <div class="bottom-row">
    <div class="card media-card">
      <div class="media-top">
        <div class="art">
          {#if mediaArt}
            <img class="art-img" src={mediaArt} alt="" />
          {:else}
            <Icon name="media" size={14} color="#11111b" />
          {/if}
        </div>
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

    <div class="card bat-card">
      <div class="title icon-row" class:good={batteryStatus === "Charging"} class:low={batteryPercent <= 20}>
        <Icon name="battery" size={12} /> {batteryPercent}%
      </div>
      <div class="sub">{batteryStatus}</div>
    </div>
  </div>
</div>
{/if}

<style>
  .sys-wrap { display: flex; flex-direction: column; gap: 8px; width: 100%; min-width: 0; }
  .grid-3 { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 7px; width: 100%; }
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

  .clickable { cursor: pointer; transition: background 120ms; }
  .clickable:hover { background: rgba(255, 255, 255, 0.14); }

  .title { font-size: 11px; font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .icon-row { display: inline-flex; align-items: center; gap: 5px; }
  .cpu-t { color: #89b4fa; }
  .ram-t { color: #cba6f7; }
  .disk-t { color: #fab387; }
  .wifi-t { color: #94e2d5; }
  .bt-t.accent { color: #74c7ec; }
  .vol-t { color: #f5c2e7; }
  .title.good { color: #a6e3a1; }
  .title.low { color: #f38ba8; }
  .sub { font-size: 9px; color: #9e9689; margin-top: 2px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

  .row-between { display: flex; justify-content: space-between; align-items: center; }
  .link-btn { background: none; border: none; color: inherit; font: inherit; font-size: 11px; font-weight: 700; padding: 0; cursor: pointer; }
  .pct { font-size: 10px; color: #9e9689; }

  .media-card { display: flex; flex-direction: column; gap: 6px; padding: 7px 10px; }
  .media-top { display: flex; align-items: center; gap: 8px; }
  .art { width: 28px; height: 28px; border-radius: 6px; background: linear-gradient(135deg, #f38ba8, #fab387, #89b4fa); color: #11111b; font-weight: 700; display: flex; align-items: center; justify-content: center; font-size: 13px; flex-shrink: 0; overflow: hidden; }
  .art-img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .media-meta { flex: 1; min-width: 0; overflow: hidden; }
  .mq-clip { overflow: hidden; width: 100%; }
  :global(.mq-run) {
    display: inline-block !important;
    overflow: visible !important;
    text-overflow: clip !important;
    animation: mqSlide var(--mq-dur, 3s) ease-in-out infinite alternate;
  }
  @keyframes mqSlide {
    0%, 16% { transform: translateX(0); }
    84%, 100% { transform: translateX(var(--mq-dist, -40px)); }
  }
  .controls { display: flex; gap: 4px; }
  .controls button { background: none; border: none; color: #eae2d4; cursor: pointer; font-size: 11px; padding: 2px 4px; border-radius: 4px; }
  .controls button:hover { background: rgba(255, 255, 255, 0.14); }
</style>
