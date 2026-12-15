<script lang="ts">
  import Icon from "./Icon.svelte";

  interface Props {
    seconds: number;
    running: boolean;
    onStart: (mins: number) => void;
    onTogglePause: () => void;
    onReset: () => void;
    onClose: () => void;
  }

  let { seconds, running, onStart, onTogglePause, onReset, onClose }: Props = $props();
  const PRESETS = [1, 5, 15, 25, 45];
  let customMins = $state("10");

  const formatted = $derived.by(() => {
    const m = Math.floor(seconds / 60);
    const s = seconds % 60;
    return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  });

  const statusLabel = $derived(
    seconds === 0 ? "Select duration" : running ? "Counting down" : "Paused",
  );

  function submitCustom(e: SubmitEvent) {
    e.preventDefault();
    const val = Number(customMins);
    if (Number.isFinite(val) && val > 0 && val <= 180) {
      onStart(Math.round(val));
    }
  }
</script>

<div class="timer-panel">
  <div class="head">
    <button class="back-link" onclick={onClose}><Icon name="back" size={12} /> Timer & Pomodoro</button>
    <span class="status-pill" class:active={running}>{statusLabel}</span>
  </div>

  <div class="clock-card">
    <span class="big-clock" class:active={seconds > 0}>{formatted}</span>
    <form class="custom-row" onsubmit={submitCustom}>
      <input type="number" min="1" max="180" bind:value={customMins} aria-label="Custom minutes" />
      <span class="unit">min</span>
      <button class="start-btn" type="submit">Start</button>
    </form>
  </div>

  <div class="presets">
    {#each PRESETS as mins}
      <button class="preset" onclick={() => onStart(mins)}>{mins}m</button>
    {/each}
  </div>

  <div class="controls">
    <button class="ctrl" disabled={seconds === 0} onclick={onTogglePause}>
      <Icon name={running ? "pause" : "play"} size={11} />
      <span>{running ? "Pause" : "Resume"}</span>
    </button>
    <button class="ctrl danger" disabled={seconds === 0} onclick={onReset}>
      <Icon name="close" size={11} />
      <span>Reset</span>
    </button>
  </div>
</div>

<style>
  .timer-panel { flex: 1; display: flex; flex-direction: column; justify-content: space-between; gap: 8px; animation: fadeIn 140ms ease-out; }
  @keyframes fadeIn { from { opacity: 0; } to { opacity: 1; } }
  .head { display: flex; justify-content: space-between; align-items: center; }
  .back-link { display: inline-flex; align-items: center; gap: 5px; background: none; border: none; padding: 0; color: #eae2d4; font: inherit; font-size: 11px; font-weight: 700; cursor: pointer; }
  .status-pill { font-size: 9px; font-weight: 700; padding: 2px 7px; border-radius: 999px; background: rgba(255, 255, 255, 0.08); color: #9e9689; }
  .status-pill.active { background: rgba(137, 180, 250, 0.18); color: #89b4fa; }

  .clock-card {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 12px 14px; border-radius: 11px;
    background: rgba(255, 255, 255, 0.06); border: 1px solid rgba(255, 255, 255, 0.1);
  }
  .big-clock { font-size: 26px; font-weight: 700; letter-spacing: 1px; font-variant-numeric: tabular-nums; color: #7a7368; }
  .big-clock.active { color: #89b4fa; }

  .custom-row { display: flex; align-items: center; gap: 6px; }
  .custom-row input { width: 46px; background: rgba(0, 0, 0, 0.28); border: 1px solid rgba(255, 255, 255, 0.12); border-radius: 7px; padding: 5px 6px; color: #eae2d4; font: inherit; font-size: 11px; text-align: center; outline: none; }
  .custom-row input:focus { border-color: #89b4fa; }
  .unit { font-size: 10px; color: #9e9689; }
  .start-btn { background: rgba(166, 227, 161, 0.2); border: none; border-radius: 7px; padding: 6px 11px; color: #a6e3a1; font: inherit; font-size: 10px; font-weight: 700; cursor: pointer; }
  .start-btn:hover { background: rgba(166, 227, 161, 0.32); }

  .presets { display: grid; grid-template-columns: repeat(5, 1fr); gap: 6px; }
  .preset {
    padding: 8px 0; border-radius: 9px; background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.1); color: #eae2d4; font: inherit; font-size: 11px; font-weight: 700; cursor: pointer;
  }
  .preset:hover { background: rgba(137, 180, 250, 0.2); border-color: rgba(137, 180, 250, 0.38); color: #89b4fa; }

  .controls { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .ctrl {
    display: flex; align-items: center; justify-content: center; gap: 6px; height: 34px;
    border-radius: 9px; background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.1);
    color: #eae2d4; font: inherit; font-size: 11px; font-weight: 700; cursor: pointer;
  }
  .ctrl:hover:not(:disabled) { background: rgba(255, 255, 255, 0.15); }
  .ctrl.danger:not(:disabled) { color: #f38ba8; }
  .ctrl:disabled { opacity: 0.35; cursor: default; }
</style>
