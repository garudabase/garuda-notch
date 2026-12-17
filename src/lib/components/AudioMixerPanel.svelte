<script lang="ts">
  import { onMount } from "svelte";
  import {
    safeInvoke,
    type AppAudioStream,
    type AudioDevice,
    type AudioDevices,
  } from "../ipc";
  import { t, type I18nKey, type Lang } from "../i18n";
  import Icon from "./Icon.svelte";
  import Slider from "./Slider.svelte";

  interface Props {
    lang?: Lang;
    onBack: () => void;
  }

  let { lang = "en", onBack }: Props = $props();
  const tr = (k: I18nKey) => t(lang, k);

  let tab = $state<"apps" | "output" | "input">("apps");
  let loading = $state(true);
  let streams = $state<AppAudioStream[]>([
    { id: "1", app: "Spotify", volume: 82, muted: false },
    { id: "2", app: "Firefox", volume: 65, muted: false },
  ]);
  let outputs = $state<AudioDevice[]>([
    { name: "speaker", description: "Ryzen HD Audio Speakers", is_default: true },
    { name: "hdmi", description: "HDMI / DisplayPort Audio", is_default: false },
  ]);
  let inputs = $state<AudioDevice[]>([
    { name: "mic", description: "Built-in Digital Microphone", is_default: true },
  ]);

  async function refreshAll() {
    loading = true;
    const [appRes, devRes] = await Promise.all([
      safeInvoke<AppAudioStream[]>("list_app_audio"),
      safeInvoke<AudioDevices>("list_audio_devices"),
    ]);
    if (appRes) streams = appRes;
    if (devRes) {
      outputs = devRes.outputs;
      inputs = devRes.inputs;
    }
    loading = false;
  }

  function setAppVol(id: string, volume: number) {
    streams = streams.map((s) => (s.id === id ? { ...s, volume } : s));
    void safeInvoke("set_app_volume", { id, volume });
  }

  function toggleAppMute(id: string) {
    streams = streams.map((s) => (s.id === id ? { ...s, muted: !s.muted } : s));
    void safeInvoke("toggle_app_mute", { id });
  }

  async function pickOutput(name: string) {
    outputs = outputs.map((d) => ({ ...d, is_default: d.name === name }));
    await safeInvoke("set_audio_output", { name });
  }

  async function pickInput(name: string) {
    inputs = inputs.map((d) => ({ ...d, is_default: d.name === name }));
    await safeInvoke("set_audio_input", { name });
  }

  onMount(() => {
    void refreshAll();
  });
</script>

<div class="audio-wrap">
  <div class="head">
    <button type="button" class="back-btn" onclick={onBack}>
      <Icon name="back" size={12} /> {tr("act.mixerTitle")}
    </button>
    <div class="seg-track">
      <button type="button" class:active={tab === "apps"} onclick={() => (tab = "apps")}>
        {tr("act.apps")} ({streams.length})
      </button>
      <button type="button" class:active={tab === "output"} onclick={() => (tab = "output")}>
        {tr("act.outputs")}
      </button>
      <button type="button" class:active={tab === "input"} onclick={() => (tab = "input")}>
        {tr("act.inputs")}
      </button>
    </div>
  </div>

  <div class="list" onwheel={(e) => e.stopPropagation()}>
    {#if loading}
      {#each [0, 1, 2] as i (i)}
        <div class="skel-row"><span class="sk" style:width={`${[72, 58, 84][i]}%`}></span></div>
      {/each}
    {:else if tab === "apps"}
      {#if streams.length === 0}
        <div class="empty">{tr("act.noStreams")}</div>
      {:else}
        {#each streams as s (s.id)}
          <div class="mix-row">
            <div class="mix-top">
              <button type="button" class="app-btn" onclick={() => toggleAppMute(s.id)}>
                <Icon name={s.muted ? "muted" : "volume"} size={11} color={s.muted ? "#f38ba8" : "#cba6f7"} />
                <span>{s.app}</span>
              </button>
              <span class="pct">{s.muted ? tr("act.muted") : `${s.volume}%`}</span>
            </div>
            <Slider
              value={s.muted ? 0 : s.volume}
              ariaLabel={`${s.app} volume`}
              gradient="linear-gradient(90deg, #cba6f7, #89b4fa)"
              glow="rgba(203, 166, 247, 0.45)"
              onChange={(v) => setAppVol(s.id, v)}
            />
          </div>
        {/each}
      {/if}
    {:else if tab === "output"}
      {#each outputs as dev (dev.name)}
        <button type="button" class="dev-row" class:active={dev.is_default} onclick={() => void pickOutput(dev.name)}>
          <Icon name="volume" size={12} color={dev.is_default ? "#a6e3a1" : "#9e9689"} />
          <span class="dev-name">{dev.description}</span>
          {#if dev.is_default}<span class="dot"></span>{/if}
        </button>
      {/each}
    {:else}
      {#each inputs as dev (dev.name)}
        <button type="button" class="dev-row" class:active={dev.is_default} onclick={() => void pickInput(dev.name)}>
          <Icon name="mic" size={12} color={dev.is_default ? "#fab387" : "#9e9689"} />
          <span class="dev-name">{dev.description}</span>
          {#if dev.is_default}<span class="dot mic"></span>{/if}
        </button>
      {/each}
    {/if}
  </div>
</div>

<style>
  .audio-wrap { display: flex; flex-direction: column; gap: 7px; height: 100%; animation: slideIn 220ms cubic-bezier(0.32, 1.2, 0.6, 1); }
  @keyframes slideIn { from { opacity: 0; filter: blur(4px); transform: translateX(14px) scale(0.98); } to { opacity: 1; filter: blur(0); transform: translateX(0) scale(1); } }

  .head { display: flex; justify-content: space-between; align-items: center; gap: 6px; }
  .back-btn {
    display: inline-flex; align-items: center; gap: 5px; flex-shrink: 0;
    background: none; border: none; padding: 0; color: #eae2d4; font: inherit; font-size: 11px; font-weight: 700; cursor: pointer;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), color 120ms;
  }
  .back-btn:hover { transform: translateX(-2px); color: var(--accent, #89b4fa); }
  .back-btn:active { transform: scale(0.94); }

  .seg-track {
    display: inline-flex; gap: 2px; padding: 2px; border-radius: 8px;
    background: rgba(0, 0, 0, 0.34); border: 1px solid rgba(255, 255, 255, 0.08);
  }
  .seg-track button {
    border: none; background: transparent; color: #9e9689; font: inherit; font-size: 9px; font-weight: 700;
    padding: 3px 7px; border-radius: 6px; cursor: pointer;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), background 120ms, color 120ms;
  }
  .seg-track button:active { transform: scale(0.92); }
  .seg-track button.active { background: rgba(203, 166, 247, 0.22); color: #cba6f7; }

  .list { flex: 1; min-height: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 6px; }
  .empty { margin: auto; color: #7a7368; font-size: 10.5px; text-align: center; }

  .mix-row {
    background: rgba(255, 255, 255, 0.07); border: 1px solid rgba(255, 255, 255, 0.09);
    border-radius: 9px; padding: 7px 10px; display: flex; flex-direction: column; gap: 5px;
  }
  .mix-top { display: flex; justify-content: space-between; align-items: center; }
  .app-btn {
    display: inline-flex; align-items: center; gap: 6px; background: none; border: none; padding: 0;
    color: #eae2d4; font: inherit; font-size: 10.5px; font-weight: 700; cursor: pointer;
  }
  .pct { font-size: 9.5px; font-weight: 700; color: #cba6f7; font-variant-numeric: tabular-nums; }

  .dev-row {
    display: flex; align-items: center; gap: 8px; width: 100%; text-align: left;
    background: rgba(255, 255, 255, 0.07); border: 1px solid rgba(255, 255, 255, 0.09);
    border-radius: 9px; padding: 8px 10px; color: #eae2d4; font: inherit; font-size: 10.5px; font-weight: 600;
    cursor: pointer; transition: transform 170ms cubic-bezier(0.34, 1.56, 0.64, 1), background 120ms, border-color 120ms;
  }
  .dev-row:hover { background: rgba(255, 255, 255, 0.13); transform: translateX(2px); }
  .dev-row:active { transform: scale(0.97); }
  .dev-row.active { border-color: rgba(166, 227, 161, 0.4); background: rgba(166, 227, 161, 0.1); }
  .dev-name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .dot { width: 7px; height: 7px; border-radius: 50%; background: #a6e3a1; flex-shrink: 0; box-shadow: 0 0 8px rgba(166, 227, 161, 0.6); }
  .dot.mic { background: #fab387; box-shadow: 0 0 8px rgba(250, 179, 135, 0.6); }

  .skel-row { padding: 10px; border-radius: 9px; background: rgba(255, 255, 255, 0.05); }
  .sk {
    display: block; height: 10px; border-radius: 999px;
    background: linear-gradient(90deg, rgba(255,255,255,0.07) 0%, rgba(255,255,255,0.18) 50%, rgba(255,255,255,0.07) 100%);
    background-size: 200% 100%; animation: skShimmer 1.3s linear infinite;
  }
  @keyframes skShimmer { from { background-position: 200% 0; } to { background-position: -200% 0; } }
</style>
