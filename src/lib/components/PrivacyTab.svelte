<script lang="ts">
  import Icon from "./Icon.svelte";
  import { t, type I18nKey, type Lang } from "../i18n";

  interface Props {
    micApps: string[];
    camApps: string[];
    screenShareApps?: string[];
    scratchpadCount?: number;
    lang?: Lang;
  }

  let { micApps, camApps, screenShareApps = [], scratchpadCount = 0, lang = "en" }: Props = $props();
  const tr = (k: I18nKey) => t(lang, k);
</script>

<div class="privacy-wrap">
  <div class="grid-2">
    <div class="card" class:mic-on={micApps.length > 0}>
      <div class="row">
        <span class="title icon-row"><Icon name="mic" size={12} color="#fab387" /> {tr("priv.mic")}</span>
        <span class="badge" class:mic={micApps.length > 0}>{micApps.length > 0 ? tr("priv.inUse") : tr("priv.idle")}</span>
      </div>
      <div class="sub">{micApps.length > 0 ? micApps.join(", ") : tr("priv.idle")}</div>
    </div>

    <div class="card" class:cam-on={camApps.length > 0}>
      <div class="row">
        <span class="title icon-row"><Icon name="cam" size={12} color="#a6e3a1" /> {tr("priv.cam")}</span>
        <span class="badge" class:cam={camApps.length > 0}>{camApps.length > 0 ? tr("priv.inUse") : tr("priv.idle")}</span>
      </div>
      <div class="sub">{camApps.length > 0 ? camApps.join(", ") : tr("priv.idle")}</div>
    </div>
  </div>

  <div class="grid-2">
    <div class="card" class:share-on={screenShareApps.length > 0}>
      <div class="row">
        <span class="title icon-row"><Icon name="screen" size={12} color="#f38ba8" /> {tr("priv.share")}</span>
        <span class="badge" class:share={screenShareApps.length > 0}>{screenShareApps.length > 0 ? tr("priv.live") : tr("priv.off")}</span>
      </div>
      <div class="sub">{screenShareApps.length > 0 ? screenShareApps.join(", ") : tr("priv.notSharing")}</div>
    </div>

    <div class="card" class:scratch-on={scratchpadCount > 0}>
      <div class="row">
        <span class="title icon-row"><Icon name="scratchpad" size={12} color="#cba6f7" /> {tr("priv.scratchpad")}</span>
        <span class="badge" class:scratch={scratchpadCount > 0}>{scratchpadCount > 0 ? `${scratchpadCount} ${tr("priv.hidden")}` : tr("priv.empty")}</span>
      </div>
      <div class="sub">{scratchpadCount > 0 ? tr("priv.scratchActive") : tr("priv.noHidden")}</div>
    </div>
  </div>
</div>

<style>
  .privacy-wrap { display: flex; flex-direction: column; gap: 8px; height: 100%; }
  .grid-2 { flex: 1; display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .card {
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 10px;
    padding: 10px 12px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 6px;
  }
  .card.mic-on { border-color: rgba(250, 179, 135, 0.45); }
  .card.cam-on { border-color: rgba(166, 227, 161, 0.45); }
  .card.share-on { border-color: rgba(243, 139, 168, 0.45); }
  .card.scratch-on { border-color: rgba(203, 166, 247, 0.45); }
  .row { display: flex; justify-content: space-between; align-items: center; }
  .title { font-size: 11px; font-weight: 700; }
  .icon-row { display: inline-flex; align-items: center; gap: 5px; }
  .badge { font-size: 10px; color: #9e9689; font-weight: 700; }
  .badge.mic { color: #fab387; }
  .badge.cam { color: #a6e3a1; }
  .badge.share { color: #f38ba8; }
  .badge.scratch { color: #cba6f7; }
  .sub { font-size: 10px; color: #9e9689; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
