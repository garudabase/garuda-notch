<script lang="ts">
  import Icon from "./Icon.svelte";
  import Slider from "./Slider.svelte";

  interface Props {
    volume: number;
    muted: boolean;
    brightness: number;
    powerProfile: "balanced" | "performance" | "power-saver";
    caffeine: boolean;
    darkMode: boolean;
    onVolumeChange: (v: number) => void;
    onToggleMute: () => void;
    onBrightnessChange: (v: number) => void;
    onCyclePower: () => void;
    onToggleCaffeine: () => void;
    onToggleDark: () => void;
    onActionToast: (msg: string) => void;
  }

  let {
    volume, muted, brightness, powerProfile, caffeine, darkMode,
    onVolumeChange, onToggleMute, onBrightnessChange, onCyclePower, onToggleCaffeine, onToggleDark, onActionToast,
  }: Props = $props();
</script>

<div class="actions-wrap">
  <div class="slider-card">
    <div class="row-between">
      <button class="link-btn icon-row" onclick={onToggleMute}><Icon name={muted ? "muted" : "volume"} size={12} color="#f5c2e7" /> {muted ? "Volume (Muted)" : "Volume"}</button>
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

  <div class="slider-card">
    <div class="row-between">
      <span class="lbl bri-lbl icon-row"><Icon name="brightness" size={12} color="#f9e2af" /> Brightness</span>
      <span class="pct">{brightness}%</span>
    </div>
    <Slider
      value={brightness}
      min={5}
      max={100}
      ariaLabel="Brightness"
      gradient="linear-gradient(90deg, #f9e2af, #fab387)"
      glow="rgba(249, 226, 175, 0.5)"
      onChange={onBrightnessChange}
    />
  </div>

  <div class="toggles-grid">
    <button class="tile" onclick={onCyclePower}>
      <Icon name="cpu" size={12} color="#89b4fa" />
      <span>{powerProfile === "performance" ? "Perf" : powerProfile === "power-saver" ? "Saver" : "Balanced"}</span>
    </button>
    <button class="tile" class:active={caffeine} onclick={onToggleCaffeine}>
      <Icon name="caffeine" size={12} color={caffeine ? "#cba6f7" : "#eae2d4"} />
      <span>{caffeine ? "Awake" : "Caffeine"}</span>
    </button>
    <button class="tile" onclick={onToggleDark}>
      <Icon name={darkMode ? "moon" : "sun"} size={12} color="#f9e2af" />
      <span>{darkMode ? "Dark" : "Light"}</span>
    </button>
    <button class="tile" onclick={() => onActionToast("Screenshot Ready")}>
      <Icon name="shot" size={12} color="#94e2d5" />
      <span>Shot</span>
    </button>
    <button class="tile" onclick={() => onActionToast("Clipboard Ready")}>
      <Icon name="clip" size={12} color="#74c7ec" />
      <span>Clip</span>
    </button>
    <button class="tile danger" onclick={() => onActionToast("Power Menu")}>
      <Icon name="power" size={12} color="#f38ba8" />
      <span>Power</span>
    </button>
  </div>
</div>

<style>
  .actions-wrap { display: flex; flex-direction: column; gap: 7px; }

  .slider-card {
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 10px;
    padding: 8px 10px;
  }

  .row-between { display: flex; justify-content: space-between; align-items: center; }
  .lbl, .link-btn { font-size: 11px; font-weight: 700; color: #eae2d4; }
  .icon-row { display: inline-flex; align-items: center; gap: 5px; }
  .link-btn { background: none; border: none; padding: 0; font-family: inherit; cursor: pointer; }
  .pct { font-size: 10px; color: #9e9689; }

  .bri-lbl { color: #f9e2af; }

  .toggles-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; }
  .tile {
    height: 36px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 9px;
    color: #eae2d4;
    font: inherit;
    font-size: 10px;
    font-weight: 700;
    cursor: pointer;
    transition: background 120ms;
  }
  .tile:hover { background: rgba(255, 255, 255, 0.15); }
  .tile.active { background: rgba(199, 197, 211, 0.24); color: #c7c5d3; }
  .tile.danger { color: #f38ba8; }
</style>
