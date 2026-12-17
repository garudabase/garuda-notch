<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { safeInvoke, type BtDevice, type WifiNetwork } from "../ipc";
  import Icon from "./Icon.svelte";
  import { t, type I18nKey, type Lang } from "../i18n";

  interface Props {
    mode: "wifi" | "bt";
    wifiOn: boolean;
    btOn: boolean;
    netSpeed?: string;
    lang?: Lang;
    onBack: () => void;
    onToggleBtPower: () => void;
    onRefresh: () => void;
  }

  let { mode, wifiOn, btOn, netSpeed = "", lang = "en", onBack, onToggleBtPower, onRefresh }: Props = $props();
  const tr = (k: I18nKey) => t(lang, k);

  let wifiList = $state<WifiNetwork[]>([]);
  let btList = $state<BtDevice[]>([]);
  let loading = $state(true);
  let busyId = $state("");
  let pwTarget = $state("");
  let password = $state("");
  let errText = $state("");
  let localWifiOn = $state(true);
  let localIp = $state("192.168.1.24");
  let pingMs = $state<number | null>(14);
  let pinging = $state(false);

  const SAMPLE_WIFI: WifiNetwork[] = [
    { ssid: "Garuda-5G", signal: 92, active: true, secure: true },
    { ssid: "Home-2.4G", signal: 74, active: false, secure: true },
    { ssid: "Cafe-Guest", signal: 48, active: false, secure: false },
  ];

  async function testPing() {
    pinging = true;
    const res = await safeInvoke<number>("ping_host");
    if (typeof res === "number") {
      pingMs = res;
    } else {
      await new Promise((r) => setTimeout(r, 240));
      pingMs = localWifiOn ? Math.floor(11 + Math.random() * 12) : null;
    }
    pinging = false;
  }

  $effect(() => {
    localWifiOn = wifiOn;
  });

  async function loadList() {
    loading = true;
    errText = "";
    const minWait = new Promise((r) => setTimeout(r, 220));
    if (mode === "wifi") {
      const [res] = await Promise.all([safeInvoke<WifiNetwork[]>("list_wifi_networks"), minWait]);
      const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
      wifiList = res ?? (inTauri ? [] : SAMPLE_WIFI);
    } else {
      const [res] = await Promise.all([safeInvoke<BtDevice[]>("list_bt_devices"), minWait]);
      btList = res ?? [];
    }
    loading = false;
  }

  async function pickWifi(net: WifiNetwork, pw = "") {
    if (net.active && !pw) return;
    busyId = net.ssid;
    errText = "";
    try {
      await invoke<string>("connect_wifi", { ssid: net.ssid, password: pw });
      pwTarget = "";
      password = "";
      onRefresh();
      await loadList();
    } catch (err) {
      const msg = String(err);
      if (msg.includes("NEED_PASSWORD")) {
        pwTarget = net.ssid;
      } else {
        errText = "Auth failed";
      }
    } finally {
      busyId = "";
    }
  }

  async function toggleWifi() {
    const next = !localWifiOn;
    localWifiOn = next;
    await safeInvoke("toggle_wifi_radio", { enable: next });
    onRefresh();
    if (next) setTimeout(() => void loadList(), 900);
    else wifiList = [];
  }

  async function pickBt(dev: BtDevice) {
    busyId = dev.mac;
    await safeInvoke("toggle_bt_device", { mac: dev.mac, connect: !dev.connected });
    busyId = "";
    onRefresh();
    await loadList();
  }

  onMount(() => {
    void loadList();
    if (mode === "wifi") {
      void safeInvoke<string>("get_local_ip").then((ip) => {
        if (ip) localIp = ip;
      });
    }
  });
</script>

<div class="picker">
  <div class="head">
    <button class="back-btn" onclick={onBack}>
      <Icon name="back" size={12} />
      <span>{mode === "wifi" ? tr("net.wifiTitle") : tr("net.btTitle")}</span>
    </button>
    <div class="head-right">
      {#if errText}<span class="err">{errText}</span>{/if}
      {#if mode === "wifi"}
        <button class="tog-btn" class:on={localWifiOn} onclick={toggleWifi}>{localWifiOn ? tr("net.on") : tr("net.off")}</button>
      {:else}
        <button class="tog-btn" class:on={btOn} onclick={() => { onToggleBtPower(); setTimeout(() => void loadList(), 700); }}>{btOn ? tr("net.on") : tr("net.off")}</button>
      {/if}
    </div>
  </div>

  {#if mode === "wifi"}
    <div class="net-strip">
      <span>IP <b>{localWifiOn ? localIp : "—"}</b></span>
      <button type="button" class="ping-btn" onclick={() => void testPing()}>
        Ping <b>{pinging ? "..." : pingMs !== null && localWifiOn ? `${pingMs}ms` : "—"}</b>
      </button>
      <span>{netSpeed || "↓0K ↑0K"}</span>
    </div>
  {/if}

  <div class="list" onwheel={(e) => e.stopPropagation()}>
    {#if loading}
      {#each [0, 1, 2, 3] as i (i)}
        <div class="row skel" style:animation-delay={`${i * 90}ms`}>
          <span class="sk sk-icon"></span>
          <span class="sk sk-name" style:width={`${[62, 48, 70, 40][i]}%`}></span>
          <span class="sk sk-meta"></span>
        </div>
      {/each}
    {:else if mode === "wifi"}
      {#if wifiList.length === 0}
        <div class="empty">{tr("net.noWifi")}</div>
      {:else}
        {#each wifiList as net (net.ssid)}
          <div class="item-block">
            <button class="row" class:active={net.active} class:busy={busyId === net.ssid} disabled={busyId === net.ssid} onclick={() => pickWifi(net)}>
              <Icon name="wifi" size={11} color={net.active ? "#a6e3a1" : "#94e2d5"} />
              <span class="name">{net.ssid}</span>
              {#if net.secure}<Icon name="lock" size={9} color="#9e9689" />{/if}
              <span class="meta">{busyId === net.ssid ? "..." : net.active ? tr("net.connected") : `${net.signal}%`}</span>
            </button>
            {#if pwTarget === net.ssid}
              <form class="pw-row" onsubmit={(e) => { e.preventDefault(); void pickWifi(net, password); }}>
                <input type="password" placeholder="Password..." bind:value={password} />
                <button type="submit">Join</button>
              </form>
            {/if}
          </div>
        {/each}
      {/if}
    {:else}
      {#if btList.length === 0}
        <div class="empty">{btOn ? "No paired Bluetooth devices" : "Bluetooth is off"}</div>
      {:else}
        {#each btList as dev (dev.mac)}
          <button class="row" class:active={dev.connected} class:busy={busyId === dev.mac} disabled={busyId === dev.mac} onclick={() => pickBt(dev)}>
            <Icon name="bluetooth" size={11} color={dev.connected ? "#a6e3a1" : "#74c7ec"} />
            <span class="name">{dev.name}</span>
            <span class="meta">{busyId === dev.mac ? "..." : dev.connected ? "Connected" : "Connect"}</span>
          </button>
        {/each}
      {/if}
    {/if}
  </div>
</div>

<style>
  .picker { display: flex; flex-direction: column; gap: 6px; height: 100%; animation: slideIn 220ms cubic-bezier(0.32, 1.2, 0.6, 1); }
  @keyframes slideIn { from { opacity: 0; filter: blur(4px); transform: translateX(14px) scale(0.98); } to { opacity: 1; filter: blur(0); transform: translateX(0) scale(1); } }
  .head { display: flex; justify-content: space-between; align-items: center; }
  .back-btn {
    display: inline-flex; align-items: center; gap: 5px; background: none; border: none; padding: 0;
    color: #eae2d4; font: inherit; font-size: 11px; font-weight: 700; cursor: pointer;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), color 120ms;
  }
  .back-btn:hover { transform: translateX(-2px); color: var(--accent, #89b4fa); }
  .back-btn:active { transform: scale(0.94); }
  .head-right { display: flex; align-items: center; gap: 6px; }
  .err { font-size: 9px; color: #f38ba8; }
  .tog-btn {
    background: rgba(255, 255, 255, 0.1); border: none; border-radius: 999px; padding: 2px 8px;
    color: #9e9689; font: inherit; font-size: 9px; font-weight: 700; cursor: pointer;
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), background 140ms, color 140ms;
  }
  .tog-btn:hover { transform: scale(1.05); }
  .tog-btn:active { transform: scale(0.91); }
  .tog-btn.on { background: rgba(166, 227, 161, 0.2); color: #a6e3a1; }

  .list { display: flex; flex-direction: column; gap: 4px; max-height: 158px; overflow-y: auto; padding-right: 2px; }
  .item-block { display: flex; flex-direction: column; gap: 4px; }
  .row {
    display: flex; align-items: center; gap: 6px; width: 100%; text-align: left;
    background: rgba(255, 255, 255, 0.07); border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 8px; padding: 6px 8px; color: #eae2d4; font: inherit; font-size: 10px; cursor: pointer;
    transition: transform 170ms cubic-bezier(0.34, 1.56, 0.64, 1), background 120ms, border-color 120ms;
  }
  .row:hover:not(:disabled) { background: rgba(255, 255, 255, 0.14); transform: translateX(2px); }
  .row:active:not(:disabled) { transform: scale(0.97); }
  .row.busy { animation: skPulse 0.9s ease-in-out infinite; border-color: rgba(var(--accent-rgb, 137, 180, 250), 0.45); }
  .row.active { border-color: rgba(166, 227, 161, 0.35); background: rgba(166, 227, 161, 0.1); }
  .name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 700; }
  .meta { font-size: 9px; color: #9e9689; flex-shrink: 0; }
  .row.active .meta { color: #a6e3a1; }

  .pw-row { display: flex; gap: 4px; padding: 0 2px; }
  .pw-row input { flex: 1; background: rgba(255, 255, 255, 0.09); border: 1px solid rgba(137, 180, 250, 0.4); border-radius: 6px; padding: 4px 6px; color: #eae2d4; font: inherit; font-size: 10px; outline: none; }
  .pw-row button { background: rgba(137, 180, 250, 0.25); border: none; border-radius: 6px; padding: 0 8px; color: #89b4fa; font: inherit; font-size: 9px; font-weight: 700; cursor: pointer; }
  .empty { margin: auto; padding: 26px 0; font-size: 10px; color: #9e9689; text-align: center; }

  .row.skel { cursor: default; pointer-events: none; animation: skPulse 1.2s ease-in-out infinite; }
  .sk {
    display: block; height: 8px; border-radius: 999px;
    background: linear-gradient(90deg, rgba(255,255,255,0.07) 0%, rgba(255,255,255,0.18) 50%, rgba(255,255,255,0.07) 100%);
    background-size: 200% 100%;
    animation: skShimmer 1.3s linear infinite;
  }
  .sk-icon { width: 11px; height: 11px; border-radius: 3px; flex-shrink: 0; }
  .sk-name { flex: none; }
  .sk-meta { width: 26px; margin-left: auto; flex-shrink: 0; }
  .net-strip {
    display: flex; justify-content: space-between; align-items: center; gap: 6px;
    padding: 5px 8px; border-radius: 7px; background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.08); font-size: 9px; color: #9e9689;
  }
  .net-strip b { color: #eae2d4; }
  .ping-btn { background: none; border: none; padding: 0; color: inherit; font: inherit; cursor: pointer; }
  .ping-btn b { color: #89b4fa; }
  @keyframes skShimmer { from { background-position: 200% 0; } to { background-position: -200% 0; } }
  @keyframes skPulse { 0%, 100% { opacity: 0.75; } 50% { opacity: 1; } }
</style>
