<script lang="ts">
  import Icon from "./Icon.svelte";

  interface Props {
    micApps: string[];
    camApps: string[];
  }

  let { micApps, camApps }: Props = $props();
</script>

<div class="privacy-wrap">
  <div class="card" class:mic-on={micApps.length > 0}>
    <div class="row">
      <span class="title icon-row"><Icon name="mic" size={12} color="#fab387" /> Microphone</span>
      <span class="badge" class:mic={micApps.length > 0}>
        {micApps.length > 0 ? "In Use" : "Idle"}
      </span>
    </div>
    <div class="sub">
      {micApps.length > 0 ? micApps.join(", ") : "No app using microphone"}
    </div>
  </div>

  <div class="card" class:cam-on={camApps.length > 0}>
    <div class="row">
      <span class="title icon-row"><Icon name="cam" size={12} color="#a6e3a1" /> Camera</span>
      <span class="badge" class:cam={camApps.length > 0}>
        {camApps.length > 0 ? "In Use" : "Idle"}
      </span>
    </div>
    <div class="sub">
      {camApps.length > 0 ? camApps.join(", ") : "No app using camera"}
    </div>
  </div>
</div>

<style>
  .privacy-wrap { display: flex; flex-direction: column; gap: 8px; }
  .card {
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 10px;
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .card.mic-on { border-color: rgba(250, 179, 135, 0.45); }
  .card.cam-on { border-color: rgba(166, 227, 161, 0.45); }
  .row { display: flex; justify-content: space-between; align-items: center; }
  .title { font-size: 11px; font-weight: 700; }
  .icon-row { display: inline-flex; align-items: center; gap: 5px; }
  .badge { font-size: 10px; color: #9e9689; font-weight: 700; }
  .badge.mic { color: #fab387; }
  .badge.cam { color: #a6e3a1; }
  .sub { font-size: 10px; color: #9e9689; }
</style>
