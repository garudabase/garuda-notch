<script lang="ts">
  import Icon from "./Icon.svelte";
  import { t, type I18nKey, type Lang } from "../i18n";

  interface Props {
    seconds: number;
    totalSeconds?: number;
    running: boolean;
    pomoPhase: "focus" | "break" | null;
    autoDnd: boolean;
    soundEnabled?: boolean;
    lang?: Lang;
    onToggleAutoDnd: () => void;
    onToggleSound?: () => void;
    onStart: (mins: number, phase?: "focus" | "break" | null) => void;
    onTogglePause: () => void;
    onReset: () => void;
    onClose: () => void;
  }

  let {
    seconds, totalSeconds = 0, running, pomoPhase, autoDnd, soundEnabled = true, lang = "en",
    onToggleAutoDnd, onToggleSound, onStart, onTogglePause, onReset, onClose,
  }: Props = $props();
  const tr = (k: I18nKey) => t(lang, k);
  const progressPct = $derived(
    totalSeconds > 0 && seconds > 0
      ? Math.min(100, Math.max(0, ((totalSeconds - seconds) / totalSeconds) * 100))
      : 0,
  );

  const PRESETS = [1, 5, 15, 25, 45];
  let customMins = $state(10);

  const formatted = $derived.by(() => {
    const m = Math.floor(seconds / 60);
    const s = seconds % 60;
    return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  });

  const statusLabel = $derived(
    seconds === 0
      ? "Select duration"
      : pomoPhase === "focus"
        ? (running ? "Focus · DND" : "Focus Paused")
        : pomoPhase === "break"
          ? (running ? "Break Time" : "Break Paused")
          : (running ? "Counting down" : "Paused"),
  );

  function stepMins(delta: number) {
    customMins = Math.max(1, Math.min(180, customMins + delta));
  }

  function submitCustom(e: SubmitEvent) {
    e.preventDefault();
    const val = Number(customMins);
    if (Number.isFinite(val) && val > 0 && val <= 180) {
      onStart(Math.round(val), null);
    }
  }
</script>

<div class="timer-panel">
  <div class="head">
    <button class="back-link" onclick={onClose}><Icon name="back" size={12} /> {tr("timer.title")}</button>
    <div class="head-right">
      {#if onToggleSound}
        <button
          type="button"
          class="sound-btn"
          class:on={soundEnabled}
          onclick={onToggleSound}
          title={soundEnabled ? "Chime sound ON" : "Chime sound OFF"}
        >
          <Icon name={soundEnabled ? "volHigh" : "volMute"} size={10} />
        </button>
      {/if}
      <span class="status-pill" class:active={running} class:focus={pomoPhase === "focus"} class:brk={pomoPhase === "break"}>{statusLabel}</span>
    </div>
  </div>

  <div class="clock-card">
    <span class="big-clock" class:active={seconds > 0} class:focus={pomoPhase === "focus"} class:brk={pomoPhase === "break"}>{formatted}</span>
    <form class="custom-row" onsubmit={submitCustom}>
      <div class="stepper">
        <button type="button" class="step-btn" onclick={() => stepMins(-5)} aria-label="Decrease 5 minutes">−</button>
        <input type="text" inputmode="numeric" bind:value={customMins} aria-label="Custom minutes" />
        <button type="button" class="step-btn" onclick={() => stepMins(5)} aria-label="Increase 5 minutes">+</button>
      </div>
      <span class="unit">m</span>
      <button class="start-btn" type="submit">{tr("timer.start")}</button>
    </form>
    {#if seconds > 0 && totalSeconds > 0}
      <div class="clock-prog">
        <div
          class="clock-prog-fill"
          class:focus={pomoPhase === "focus"}
          class:brk={pomoPhase === "break"}
          style:width={`${progressPct}%`}
        ></div>
      </div>
    {/if}
  </div>

  <div class="pomo-row">
    <button class="pomo-btn focus" onclick={() => onStart(25, "focus")}>Focus 25m</button>
    <button class="pomo-btn brk" onclick={() => onStart(5, "break")}>Break 5m</button>
    <button class="pomo-btn brk" onclick={() => onStart(15, "break")}>Long 15m</button>
    <button class="pomo-btn dnd-opt" class:on={autoDnd} onclick={onToggleAutoDnd} title="Auto-enable DND during Focus">
      <Icon name="bell" size={10} /> {autoDnd ? tr("timer.autoDnd") : tr("timer.dndOff")}
    </button>
  </div>

  <div class="presets">
    {#each PRESETS as mins}
      <button class="preset" onclick={() => onStart(mins, null)}>{mins}m</button>
    {/each}
  </div>

  <div class="controls">
    <button class="ctrl" disabled={seconds === 0} onclick={onTogglePause}>
      <Icon name={running ? "pause" : "play"} size={11} />
      <span>{running ? tr("timer.pause") : tr("timer.resume")}</span>
    </button>
    <button class="ctrl danger" disabled={seconds === 0} onclick={onReset}>
      <Icon name="close" size={11} />
      <span>{tr("timer.reset")}</span>
    </button>
  </div>
</div>

<style>
  .timer-panel { flex: 1; display: flex; flex-direction: column; justify-content: space-between; gap: 6px; animation: fadeIn 140ms ease-out; }
  @keyframes fadeIn { from { opacity: 0; } to { opacity: 1; } }
  .head { display: flex; justify-content: space-between; align-items: center; }
  .head-right { display: inline-flex; align-items: center; gap: 5px; }
  .sound-btn {
    width: 22px; height: 20px; border-radius: 6px; border: 1px solid rgba(255, 255, 255, 0.1);
    background: rgba(255, 255, 255, 0.06); color: #7a7368; cursor: pointer;
    display: inline-flex; align-items: center; justify-content: center;
  }
  .sound-btn.on { color: #a6e3a1; border-color: rgba(166, 227, 161, 0.3); background: rgba(166, 227, 161, 0.12); }
  .back-link { display: inline-flex; align-items: center; gap: 5px; background: none; border: none; padding: 0; color: #eae2d4; font: inherit; font-size: 11px; font-weight: 700; cursor: pointer; }
  .status-pill { font-size: 9px; font-weight: 700; padding: 2px 7px; border-radius: 999px; background: rgba(255, 255, 255, 0.08); color: #9e9689; }
  .status-pill.active { background: rgba(137, 180, 250, 0.18); color: #89b4fa; }
  .status-pill.focus { background: rgba(203, 166, 247, 0.2); color: #cba6f7; }
  .status-pill.brk { background: rgba(166, 227, 161, 0.18); color: #a6e3a1; }

  .clock-card {
    position: relative; overflow: hidden;
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 9px 12px 11px; border-radius: 11px;
    background: rgba(255, 255, 255, 0.06); border: 1px solid rgba(255, 255, 255, 0.1);
  }
  .clock-prog {
    position: absolute; left: 0; right: 0; bottom: 0; height: 3px;
    background: rgba(255, 255, 255, 0.08);
  }
  .clock-prog-fill {
    height: 100%; background: var(--accent, #89b4fa); transition: width 450ms linear;
  }
  .clock-prog-fill.focus { background: #cba6f7; }
  .clock-prog-fill.brk { background: #a6e3a1; }
  .big-clock { font-size: 24px; font-weight: 700; letter-spacing: 1px; font-variant-numeric: tabular-nums; color: #7a7368; }
  .big-clock.active { color: #89b4fa; }
  .big-clock.focus { color: #cba6f7; }
  .big-clock.brk { color: #a6e3a1; }

  .custom-row { display: flex; align-items: center; gap: 5px; }
  .stepper {
    display: inline-flex; align-items: center;
    background: rgba(0, 0, 0, 0.28); border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 8px; overflow: hidden;
  }
  .step-btn {
    width: 22px; height: 24px; background: rgba(255, 255, 255, 0.06); border: none;
    color: #d0c8ba; font: inherit; font-size: 13px; font-weight: 700; cursor: pointer;
    display: inline-flex; align-items: center; justify-content: center;
  }
  .step-btn:hover { background: rgba(255, 255, 255, 0.14); color: #eae2d4; }
  .stepper input {
    width: 32px; background: transparent; border: none; padding: 3px 0;
    color: #eae2d4; font: inherit; font-size: 11px; font-weight: 700; text-align: center; outline: none;
    -moz-appearance: textfield; appearance: textfield;
  }
  .stepper input::-webkit-inner-spin-button,
  .stepper input::-webkit-outer-spin-button { -webkit-appearance: none; margin: 0; }
  .unit { font-size: 10px; color: #9e9689; }
  .start-btn { background: rgba(166, 227, 161, 0.2); border: none; border-radius: 7px; padding: 5px 10px; color: #a6e3a1; font: inherit; font-size: 10px; font-weight: 700; cursor: pointer; }
  .start-btn:hover { background: rgba(166, 227, 161, 0.32); }

  .pomo-row { display: grid; grid-template-columns: repeat(4, 1fr); gap: 5px; }
  .pomo-btn {
    display: inline-flex; align-items: center; justify-content: center; gap: 4px;
    padding: 6px 4px; border-radius: 8px; border: 1px solid rgba(255, 255, 255, 0.1);
    background: rgba(255, 255, 255, 0.06); color: #d0c8ba; font: inherit; font-size: 9.5px; font-weight: 700; cursor: pointer;
  }
  .pomo-btn.focus { color: #cba6f7; border-color: rgba(203, 166, 247, 0.28); background: rgba(203, 166, 247, 0.12); }
  .pomo-btn.focus:hover { background: rgba(203, 166, 247, 0.24); }
  .pomo-btn.brk { color: #a6e3a1; border-color: rgba(166, 227, 161, 0.24); background: rgba(166, 227, 161, 0.1); }
  .pomo-btn.brk:hover { background: rgba(166, 227, 161, 0.22); }
  .pomo-btn.dnd-opt.on { color: #f38ba8; border-color: rgba(243, 139, 168, 0.3); background: rgba(243, 139, 168, 0.14); }

  .presets { display: grid; grid-template-columns: repeat(5, 1fr); gap: 5px; }
  .preset {
    padding: 6px 0; border-radius: 8px; background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.1); color: #eae2d4; font: inherit; font-size: 10.5px; font-weight: 700; cursor: pointer;
  }
  .preset:hover { background: rgba(137, 180, 250, 0.2); border-color: rgba(137, 180, 250, 0.38); color: #89b4fa; }

  .controls { display: grid; grid-template-columns: 1fr 1fr; gap: 7px; }
  .ctrl {
    display: flex; align-items: center; justify-content: center; gap: 5px;
    padding: 7px; border-radius: 9px; border: 1px solid rgba(255, 255, 255, 0.1);
    background: rgba(255, 255, 255, 0.08); color: #eae2d4; font: inherit; font-size: 10.5px; font-weight: 700; cursor: pointer;
  }
  .ctrl:hover:not(:disabled) { background: rgba(255, 255, 255, 0.15); }
  .ctrl.danger:hover:not(:disabled) { background: rgba(243, 139, 168, 0.2); color: #f38ba8; }
  .ctrl:disabled { opacity: 0.4; cursor: default; }
</style>
