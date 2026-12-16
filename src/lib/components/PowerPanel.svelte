<script lang="ts">
  import Icon from "./Icon.svelte";
  import { t, type I18nKey, type Lang } from "../i18n";

  interface Props {
    confirmPower: "reboot" | "poweroff" | null;
    lang?: Lang;
    onBack: () => void;
    onAction: (action: "lock" | "suspend" | "reboot" | "poweroff") => void;
  }

  let { confirmPower, lang = "en", onBack, onAction }: Props = $props();
  const tr = (k: I18nKey) => t(lang, k);
</script>

<div class="power-panel">
  <div class="power-head">
    <button class="back-link" onclick={onBack}>
      <Icon name="back" size={12} /> {tr("power.title")}
    </button>
  </div>
  <div class="power-grid">
    <button class="power-card" onclick={() => onAction("lock")}>
      <Icon name="lock" size={15} color="#89b4fa" />
      <span>{tr("power.lock")}</span>
    </button>
    <button class="power-card" onclick={() => onAction("suspend")}>
      <Icon name="moon" size={15} color="#cba6f7" />
      <span>{tr("power.sleep")}</span>
    </button>
    <button class="power-card warn" onclick={() => onAction("reboot")}>
      <Icon name="reboot" size={15} color="#fab387" />
      <span>{confirmPower === "reboot" ? tr("power.confirmReboot") : tr("power.reboot")}</span>
    </button>
    <button class="power-card danger" onclick={() => onAction("poweroff")}>
      <Icon name="power" size={15} color="#f38ba8" />
      <span>{confirmPower === "poweroff" ? tr("power.confirmOff") : tr("power.shutdown")}</span>
    </button>
  </div>
</div>

<style>
  .power-panel { flex: 1; display: flex; flex-direction: column; gap: 8px; animation: fadeIn 150ms ease-out; }
  @keyframes fadeIn { from { opacity: 0; } to { opacity: 1; } }
  .power-head { display: flex; align-items: center; }
  .back-link { display: inline-flex; align-items: center; gap: 5px; background: none; border: none; padding: 0; color: #eae2d4; font: inherit; font-size: 11px; font-weight: 700; cursor: pointer; }
  .power-grid { flex: 1; display: grid; grid-template-columns: repeat(2, 1fr); gap: 8px; }
  .power-card {
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px;
    background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 10px; color: #eae2d4; font: inherit; font-size: 11px; font-weight: 700;
    cursor: pointer; transition: background 120ms;
  }
  .power-card:hover { background: rgba(255, 255, 255, 0.15); }
  .power-card.warn { color: #fab387; }
  .power-card.danger { color: #f38ba8; }
</style>
