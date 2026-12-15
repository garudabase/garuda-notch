<script lang="ts">
  import { safeInvoke, type ClipItem } from "../ipc";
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

  let subView = $state<"main" | "clip" | "power">("main");
  let clips = $state<ClipItem[]>([]);
  let confirmAction = $state<"reboot" | "poweroff" | null>(null);

  async function openClipView() {
    subView = "clip";
    clips = (await safeInvoke<ClipItem[]>("list_clipboard")) ?? [];
  }

  async function pickClip(item: ClipItem) {
    await safeInvoke("activate_clipboard_item", { id: item.id });
    subView = "main";
    onActionToast(item.is_binary ? "Image Copied!" : "Copied!");
  }

  async function wipeClips() {
    await safeInvoke("clear_clipboard_history");
    clips = [];
  }

  async function runPower(action: "lock" | "suspend" | "reboot" | "poweroff") {
    if ((action === "reboot" || action === "poweroff") && confirmAction !== action) {
      confirmAction = action;
      return;
    }
    confirmAction = null;
    subView = "main";
    await safeInvoke("power_action", { action });
  }
</script>

{#if subView === "main"}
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
      <button class="tile" onclick={() => onActionToast("Screenshot Saved!")}>
        <Icon name="shot" size={12} color="#94e2d5" />
        <span>Shot</span>
      </button>
      <button class="tile" onclick={openClipView}>
        <Icon name="clip" size={12} color="#74c7ec" />
        <span>Clip</span>
      </button>
      <button class="tile danger" onclick={() => { confirmAction = null; subView = "power"; }}>
        <Icon name="power" size={12} color="#f38ba8" />
        <span>Power</span>
      </button>
    </div>
  </div>
{:else if subView === "clip"}
  <div class="sub-wrap">
    <div class="row-between">
      <button class="link-btn icon-row" onclick={() => (subView = "main")}><Icon name="back" size={12} /> Clipboard ({clips.length})</button>
      {#if clips.length > 0}<button class="mini-btn" onclick={wipeClips}>Wipe</button>{/if}
    </div>
    <div class="clip-list" onwheel={(e) => e.stopPropagation()}>
      {#if clips.length === 0}
        <div class="empty">Clipboard history is empty</div>
      {:else}
        {#each clips as item (item.id)}
          <button class="clip-row" onclick={() => pickClip(item)}>
            {#if item.is_binary}<span class="img-tag">IMG</span>{/if}
            <span class="clip-text">{item.preview}</span>
          </button>
        {/each}
      {/if}
    </div>
  </div>
{:else}
  <div class="sub-wrap">
    <div class="row-between">
      <button class="link-btn icon-row" onclick={() => { confirmAction = null; subView = "main"; }}><Icon name="back" size={12} /> Power Session</button>
    </div>
    <div class="power-grid">
      <button class="power-tile" onclick={() => runPower("lock")}>
        <Icon name="lock" size={14} color="#89b4fa" />
        <span>Lock</span>
      </button>
      <button class="power-tile" onclick={() => runPower("suspend")}>
        <Icon name="moon" size={14} color="#cba6f7" />
        <span>Sleep</span>
      </button>
      <button class="power-tile warn" onclick={() => runPower("reboot")}>
        <Icon name="reboot" size={14} color="#fab387" />
        <span>{confirmAction === "reboot" ? "Confirm Reboot?" : "Reboot"}</span>
      </button>
      <button class="power-tile danger" onclick={() => runPower("poweroff")}>
        <Icon name="power" size={14} color="#f38ba8" />
        <span>{confirmAction === "poweroff" ? "Confirm Off?" : "Shut Down"}</span>
      </button>
    </div>
  </div>
{/if}

<style>
  .actions-wrap, .sub-wrap { display: flex; flex-direction: column; gap: 7px; height: 100%; }
  .slider-card { background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 10px; padding: 8px 10px; }
  .row-between { display: flex; justify-content: space-between; align-items: center; }
  .lbl, .link-btn { font-size: 11px; font-weight: 700; color: #eae2d4; }
  .icon-row { display: inline-flex; align-items: center; gap: 5px; }
  .link-btn { background: none; border: none; padding: 0; font-family: inherit; cursor: pointer; }
  .pct { font-size: 10px; color: #9e9689; }
  .bri-lbl { color: #f9e2af; }

  .toggles-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; }
  .tile, .power-tile {
    display: flex; align-items: center; justify-content: center; gap: 5px;
    background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 9px; color: #eae2d4; font: inherit; font-size: 10px; font-weight: 700;
    cursor: pointer; transition: background 120ms;
  }
  .tile { height: 36px; }
  .tile:hover, .power-tile:hover { background: rgba(255, 255, 255, 0.15); }
  .tile.active { background: rgba(199, 197, 211, 0.24); color: #c7c5d3; }
  .tile.danger, .power-tile.danger { color: #f38ba8; }
  .power-tile.warn { color: #fab387; }

  .power-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 7px; flex: 1; }
  .power-tile { height: 68px; flex-direction: column; gap: 6px; font-size: 11px; }

  .mini-btn { background: rgba(243, 139, 168, 0.16); border: none; color: #f38ba8; border-radius: 6px; padding: 2px 7px; font: inherit; font-size: 9px; font-weight: 700; cursor: pointer; }
  .clip-list { display: flex; flex-direction: column; gap: 4px; max-height: 158px; overflow-y: auto; padding-right: 2px; }
  .clip-row {
    display: flex; align-items: center; gap: 6px; width: 100%; text-align: left;
    background: rgba(255, 255, 255, 0.07); border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 7px; padding: 6px 8px; color: #eae2d4; font: inherit; font-size: 10px; cursor: pointer;
  }
  .clip-row:hover { background: rgba(255, 255, 255, 0.14); }
  .clip-text { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; flex: 1; }
  .img-tag { background: rgba(116, 199, 236, 0.2); color: #74c7ec; font-size: 8px; font-weight: 700; padding: 1px 4px; border-radius: 4px; flex-shrink: 0; }
  .empty { font-size: 10px; color: #9e9689; text-align: center; padding: 28px 0; }
</style>
