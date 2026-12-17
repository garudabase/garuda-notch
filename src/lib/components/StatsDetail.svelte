<script lang="ts">
  import { onMount } from "svelte";
  import { safeInvoke, type DiskPart, type ProcInfo, type ProcessMonitor } from "../ipc";
  import Icon from "./Icon.svelte";
  import { t, type I18nKey, type Lang } from "../i18n";

  interface Props {
    cpuPercent: number;
    cpuTemp: number;
    cpuName: string;
    ramText: string;
    diskText: string;
    lang?: Lang;
    onClose: () => void;
  }

  let { cpuPercent, cpuTemp, cpuName, ramText, diskText, lang = "en", onClose }: Props = $props();
  const tr = (k: I18nKey) => t(lang, k);
  let sortBy = $state<"cpu" | "ram">("cpu");
  let confirmPid = $state<number | null>(null);
  let confirmTimer: ReturnType<typeof setTimeout> | undefined;

  function extractPct(text: string): number {
    const m = text.match(/(\d+)%/);
    return m ? Math.min(100, Math.max(0, Number(m[1]))) : 0;
  }

  let procs = $state<ProcInfo[]>([
    { pid: 1012, name: "firefox", cpu: 14.2, ram: 2.4 },
    { pid: 2048, name: "code", cpu: 6.8, ram: 3.1 },
    { pid: 3091, name: "garuda-notch", cpu: 2.4, ram: 0.2 },
    { pid: 4120, name: "discord", cpu: 1.5, ram: 0.7 },
  ]);

  let disks = $state<DiskPart[]>([
    { mount: "/", label: "403/453G", pct: 89 },
    { mount: "/boot", label: "184/512M", pct: 36 },
  ]);

  async function refreshMonitor() {
    const res = await safeInvoke<ProcessMonitor>("get_process_monitor");
    if (!res) return;
    procs = res.procs;
    if (res.disks.length > 0) disks = res.disks;
  }

  onMount(() => {
    void refreshMonitor();
    const id = setInterval(() => void refreshMonitor(), 2000);
    return () => clearInterval(id);
  });

  const sortedProcs = $derived(
    [...procs].sort((a, b) => (sortBy === "cpu" ? b.cpu - a.cpu : b.ram - a.ram)),
  );

  async function handleKill(pid: number) {
    if (confirmPid !== pid) {
      confirmPid = pid;
      if (confirmTimer) clearTimeout(confirmTimer);
      confirmTimer = setTimeout(() => {
        if (confirmPid === pid) confirmPid = null;
      }, 2500);
      return;
    }
    confirmPid = null;
    await safeInvoke("kill_process", { pid });
    procs = procs.filter((p) => p.pid !== pid);
  }

  const ramPct = $derived(extractPct(ramText));
  const diskPct = $derived(extractPct(diskText));
</script>

<div class="detail-wrap">
  <div class="head">
    <button class="back-btn" onclick={onClose}>
      <Icon name="back" size={12} /> {tr("sys.monitor")}
    </button>
    <span class="cpu-chip">{cpuName}</span>
  </div>

  <div class="summary-3">
    <div class="m-card">
      <div class="m-top">
        <span class="m-lbl cpu"><Icon name="cpu" size={11} /> CPU</span>
        <span class="m-val">{cpuPercent}%{cpuTemp > 0 ? ` · ${cpuTemp}°` : ""}</span>
      </div>
      <div class="bar"><div class="fill cpu" style:width={`${Math.max(4, cpuPercent)}%`}></div></div>
    </div>
    <div class="m-card">
      <div class="m-top">
        <span class="m-lbl ram"><Icon name="ram" size={11} /> RAM</span>
        <span class="m-val">{ramPct}%</span>
      </div>
      <div class="bar"><div class="fill ram" style:width={`${Math.max(4, ramPct)}%`}></div></div>
      <div class="m-sub">{ramText.replace(/\s*\(\d+%\)/, "")}</div>
    </div>
    <div class="m-card">
      <div class="m-top">
        <span class="m-lbl disk"><Icon name="storage" size={11} /> Disk</span>
        <span class="m-val">{diskPct}%</span>
      </div>
      <div class="bar"><div class="fill disk" style:width={`${Math.max(4, diskPct)}%`}></div></div>
      <div class="m-sub">{diskText.replace(/\s*\(\d+%\)/, "")}</div>
    </div>
  </div>

  <div class="bottom-2" onwheel={(e) => e.stopPropagation()}>
    <div class="panel">
      <div class="p-head">
        <span>{tr("sys.topProcs")}</span>
        <span class="sort-btns">
          <button type="button" class:on={sortBy === "cpu"} onclick={() => (sortBy = "cpu")}>CPU{sortBy === "cpu" ? "↓" : ""}</button>
          <button type="button" class:on={sortBy === "ram"} onclick={() => (sortBy = "ram")}>RAM{sortBy === "ram" ? "↓" : ""}</button>
        </span>
      </div>
      {#each sortedProcs as p (p.pid)}
        <div class="p-row">
          <span class="p-name" title={`PID ${p.pid}`}>{p.name}</span>
          <span class="p-right">
            <span class="p-meta"><b class="cpu-c">{p.cpu.toFixed(1)}%</b> · <b class="ram-c">{p.ram.toFixed(1)}G</b></span>
            <button
              type="button"
              class="kill-btn"
              class:confirm={confirmPid === p.pid}
              title={confirmPid === p.pid ? "Click again to kill" : `Kill ${p.name} (${p.pid})`}
              onclick={() => void handleKill(p.pid)}
            >
              {#if confirmPid === p.pid}{tr("sys.killConfirm")}{:else}<Icon name="close" size={9} />{/if}
            </button>
          </span>
        </div>
      {/each}
    </div>

    <div class="panel">
      <div class="p-head"><span>{tr("sys.partitions")}</span><span>{tr("sys.used")}</span></div>
      {#each disks as d (d.mount)}
        <div class="d-item">
          <div class="p-row">
            <span class="p-name">{d.mount}</span>
            <span class="p-meta">{d.label}</span>
          </div>
          <div class="bar"><div class="fill disk" style:width={`${d.pct}%`}></div></div>
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .detail-wrap { display: flex; flex-direction: column; gap: 7px; height: 100%; animation: slideIn 220ms cubic-bezier(0.32, 1.2, 0.6, 1); }
  @keyframes slideIn { from { opacity: 0; filter: blur(4px); transform: translateX(14px) scale(0.98); } to { opacity: 1; filter: blur(0); transform: translateX(0) scale(1); } }

  .head { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
  .back-btn {
    display: inline-flex; align-items: center; gap: 5px; flex-shrink: 0;
    background: none; border: none; padding: 0; color: #eae2d4; font: inherit; font-size: 11px; font-weight: 700; cursor: pointer;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), color 120ms;
  }
  .back-btn:hover { transform: translateX(-2px); color: var(--accent, #89b4fa); }
  .back-btn:active { transform: scale(0.94); }
  .cpu-chip {
    font-size: 9px; color: #9e9689; background: rgba(255, 255, 255, 0.06);
    padding: 2px 7px; border-radius: 999px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }

  .summary-3 { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; }
  .m-card {
    background: rgba(255, 255, 255, 0.07); border: 1px solid rgba(255, 255, 255, 0.09);
    border-radius: 9px; padding: 6px 8px; display: flex; flex-direction: column; gap: 4px;
  }
  .m-top { display: flex; justify-content: space-between; align-items: center; gap: 4px; }
  .m-lbl { display: inline-flex; align-items: center; gap: 4px; font-size: 10px; font-weight: 700; }
  .m-lbl.cpu { color: #89b4fa; }
  .m-lbl.ram { color: #cba6f7; }
  .m-lbl.disk { color: #fab387; }
  .m-val { font-size: 9.5px; font-weight: 700; color: #eae2d4; }
  .m-sub { font-size: 8.5px; color: #9e9689; }

  .bar { width: 100%; height: 4px; border-radius: 999px; background: rgba(255, 255, 255, 0.12); overflow: hidden; }
  .fill { height: 100%; border-radius: 999px; transition: width 200ms ease; }
  .fill.cpu { background: linear-gradient(90deg, #89b4fa, #74c7ec); }
  .fill.ram { background: linear-gradient(90deg, #cba6f7, #f5c2e7); }
  .fill.disk { background: linear-gradient(90deg, #fab387, #f9e2af); }

  .bottom-2 { flex: 1; min-height: 0; display: grid; grid-template-columns: 1.35fr 1fr; gap: 6px; }
  .panel {
    background: rgba(255, 255, 255, 0.06); border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 9px; padding: 6px 8px; display: flex; flex-direction: column; gap: 4px; overflow-y: auto;
  }
  .p-head { display: flex; justify-content: space-between; align-items: center; font-size: 8.5px; font-weight: 700; color: #9e9689; text-transform: uppercase; letter-spacing: 0.3px; }
  .sort-btns { display: inline-flex; gap: 3px; }
  .sort-btns button {
    border: none; background: rgba(255, 255, 255, 0.06); color: #9e9689; border-radius: 4px;
    padding: 1px 4px; font: inherit; font-size: 8px; font-weight: 700; cursor: pointer;
  }
  .sort-btns button.on { background: rgba(137, 180, 250, 0.2); color: #89b4fa; }
  .p-row { display: flex; justify-content: space-between; align-items: center; gap: 6px; font-size: 9.5px; }
  .p-name { font-weight: 700; color: #eae2d4; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .p-right { display: inline-flex; align-items: center; gap: 5px; flex-shrink: 0; }
  .p-meta { color: #9e9689; font-size: 9px; font-variant-numeric: tabular-nums; flex-shrink: 0; }
  .kill-btn {
    height: 16px; min-width: 16px; padding: 0 3px; border: none; border-radius: 4px;
    background: rgba(255, 255, 255, 0.06); color: #9e9689; font: inherit; font-size: 8px; font-weight: 700;
    display: inline-flex; align-items: center; justify-content: center; cursor: pointer;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), background 120ms, color 120ms;
  }
  .kill-btn:hover { background: rgba(243, 139, 168, 0.22); color: #f38ba8; transform: scale(1.08); }
  .kill-btn:active { transform: scale(0.88); }
  .kill-btn.confirm { background: #f38ba8; color: #11111b; padding: 0 5px; }
  .cpu-c { color: #89b4fa; font-weight: 700; }
  .ram-c { color: #cba6f7; font-weight: 700; }
  .d-item { display: flex; flex-direction: column; gap: 3px; }
</style>
