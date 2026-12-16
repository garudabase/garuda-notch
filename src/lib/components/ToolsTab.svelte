<script lang="ts">
  import { onMount } from "svelte";
  import { safeInvoke } from "../ipc";
  import {
    aesDecrypt,
    aesEncrypt,
    decodeJwt,
    genHexSecret,
    genNanoId,
    genPassword,
    genUuid,
    hexToHsv,
    hexToRgb,
    hsvToHex,
    sha256Hex,
    type PortEntry,
  } from "../tools";
  import Icon from "./Icon.svelte";
  import { t, type I18nKey, type Lang } from "../i18n";

  interface Props {
    wifiSsid: string;
    netSpeed: string;
    lang?: Lang;
    onPickScreenColor?: () => Promise<string | null>;
    onToast: (msg: string) => void;
  }

  type Category = "all" | "net" | "ui" | "dev" | "sec" | "sys";

  const CAT_KEY = "garuda-notch-tools-cat";
  const HISTORY_KEY = "garuda-notch-color-history";
  const DEFAULT_COLORS = ["#89B4FA", "#A6E3A1", "#F38BA8", "#FAB387", "#CBA6F7"];
  const SAMPLE_PORTS: PortEntry[] = [
    { port: 1420, pid: 4120, process: "vite" },
    { port: 3000, pid: 5218, process: "node" },
    { port: 5432, pid: 1844, process: "postgres" },
  ];

  function loadCat(): Category {
    try {
      const v = localStorage.getItem(CAT_KEY) as Category | null;
      if (v && ["all", "net", "ui", "dev", "sec", "sys"].includes(v)) return v;
    } catch {}
    return "all";
  }

  function loadHistory(): string[] {
    try {
      const raw = localStorage.getItem(HISTORY_KEY);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (Array.isArray(parsed) && parsed.length > 0) return parsed.slice(0, 6);
      }
    } catch {}
    return DEFAULT_COLORS;
  }

  let { wifiSsid, netSpeed, lang = "en", onPickScreenColor, onToast }: Props = $props();
  const tr = (key: I18nKey) => t(lang, key);
  let cat = $state<Category>(loadCat());
  let copiedKey = $state("");
  let copiedTimer: ReturnType<typeof setTimeout> | undefined;

  // Networking
  let localIp = $state("192.168.1.24");
  let publicIp = $state("");
  let loadingPubIp = $state(false);
  let pingMs = $state<number | null>(14);
  let pinging = $state(false);
  let ports = $state<PortEntry[]>(SAMPLE_PORTS);
  let confirmKillPid = $state<number | null>(null);
  let killTimer: ReturnType<typeof setTimeout> | undefined;

  // Frontend / UI
  const initialColor = loadHistory()[0] ?? "#89B4FA";
  const initialHsv = hexToHsv(initialColor);
  let pickingScreen = $state(false);
  let pickerOpen = $state(false);
  let recentColors = $state<string[]>(loadHistory());
  let pickedColor = $state(initialColor);
  let hue = $state(initialHsv.h);
  let sat = $state(initialHsv.s);
  let val = $state(initialHsv.v);
  let hexDraft = $state(initialColor);
  let svDragging = false;
  let svEl: HTMLDivElement | undefined = $state();
  let colorFmt = $state<"hex" | "rgb">("hex");
  let pxVal = $state("16");
  let basePx = $state(16);

  // Backend / Dev
  let devOut = $state("");
  let codecFmt = $state<"base64" | "url" | "jwt" | "json">("base64");
  let codecDir = $state<"encode" | "decode">("encode");
  let codecInput = $state("");

  // Security
  let secOut = $state("");
  let cryptoDir = $state<"encrypt" | "decrypt">("encrypt");
  let cryptoKey = $state("");
  let cryptoInput = $state("");
  let cryptoOut = $state("");
  let cryptoErr = $state("");
  let cryptoBusy = $state(false);
  let hashInput = $state("");
  let hashOut = $state("");

  const codecResult = $derived.by((): { out: string; badge: { text: string; ok: boolean } | null } => {
    const src = codecInput.trim();
    if (!src) return { out: "", badge: null };
    try {
      if (codecFmt === "base64") {
        const out =
          codecDir === "encode"
            ? btoa(unescape(encodeURIComponent(src)))
            : decodeURIComponent(escape(atob(src)));
        return { out, badge: null };
      }
      if (codecFmt === "url") {
        const out = codecDir === "encode" ? encodeURIComponent(src) : decodeURIComponent(src);
        return { out, badge: null };
      }
      if (codecFmt === "json") {
        const parsed = JSON.parse(src);
        const out = codecDir === "encode" ? JSON.stringify(parsed, null, 2) : JSON.stringify(parsed);
        return { out, badge: { text: "Valid JSON", ok: true } };
      }
      const res = decodeJwt(src);
      return {
        out: res.summary,
        badge: res.expired === null ? null : res.expired ? { text: "Expired", ok: false } : { text: "Valid", ok: true },
      };
    } catch {
      return { out: "", badge: { text: "Invalid input", ok: false } };
    }
  });

  const connected = $derived(!!wifiSsid && wifiSsid !== "Offline" && wifiSsid !== "Disconnected");
  const show = (c: Exclude<Category, "all">) => cat === "all" || cat === c;
  const colorDisplay = $derived(colorFmt === "hex" ? pickedColor.toUpperCase() : hexToRgb(pickedColor));
  const remVal = $derived.by(() => {
    const n = Number(pxVal);
    if (!Number.isFinite(n) || basePx <= 0) return "—";
    return `${parseFloat((n / basePx).toFixed(4))}rem`;
  });

  $effect(() => {
    try {
      localStorage.setItem(CAT_KEY, cat);
    } catch {}
  });

  async function copyText(val: string, key: string) {
    if (!val || val === "—") return;
    const ok = await safeInvoke("copy_clipboard_text", { text: val });
    if (ok === null) {
      await navigator.clipboard?.writeText(val).catch(() => {});
    }
    copiedKey = key;
    if (copiedTimer) clearTimeout(copiedTimer);
    copiedTimer = setTimeout(() => (copiedKey = ""), 1400);
  }

  function pushColor(hex: string, syncHsv = true) {
    const norm = hex.trim().toUpperCase();
    pickedColor = norm;
    hexDraft = norm;
    if (syncHsv) {
      const hsv = hexToHsv(norm);
      hue = hsv.h;
      sat = hsv.s;
      val = hsv.v;
    }
    const next = [norm, ...recentColors.filter((c) => c.toUpperCase() !== norm)].slice(0, 6);
    recentColors = next;
    try {
      localStorage.setItem(HISTORY_KEY, JSON.stringify(next));
    } catch {}
  }

  function updateFromSvPointer(e: PointerEvent) {
    if (!svEl) return;
    const rect = svEl.getBoundingClientRect();
    const x = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    const y = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height));
    sat = Math.round(x * 100);
    val = Math.round((1 - y) * 100);
    pickedColor = hsvToHex(hue, sat, val);
    hexDraft = pickedColor;
  }

  function handleHueInput(e: Event) {
    hue = Number((e.currentTarget as HTMLInputElement).value);
    pickedColor = hsvToHex(hue, sat, val);
    hexDraft = pickedColor;
  }

  function commitPickerColor() {
    pushColor(pickedColor, false);
  }

  function handleHexInput(e: Event) {
    const v = (e.currentTarget as HTMLInputElement).value.trim();
    hexDraft = v;
    if (/^#[0-9a-fA-F]{6}$/.test(v)) {
      pushColor(v, true);
    }
  }

  async function refreshPorts() {
    const res = await safeInvoke<PortEntry[]>("list_open_ports");
    if (res) {
      ports = res;
    } else {
      ports = [...SAMPLE_PORTS];
    }
  }

  onMount(() => {
    void safeInvoke<string>("get_local_ip").then((ip) => {
      if (ip) localIp = ip;
    });
    void refreshPorts();
  });

  async function testPing() {
    pinging = true;
    const res = await safeInvoke<number>("ping_host");
    if (typeof res === "number") {
      pingMs = res;
    } else {
      await new Promise((r) => setTimeout(r, 240));
      pingMs = connected ? Math.floor(10 + Math.random() * 14) : null;
    }
    pinging = false;
  }

  async function checkPublicIp() {
    if (publicIp) {
      await copyText(publicIp, "pubip");
      return;
    }
    loadingPubIp = true;
    try {
      const res = await fetch("https://api.ipify.org?format=json");
      const data = (await res.json()) as { ip?: string };
      if (data.ip) publicIp = data.ip;
    } catch {
      onToast("Gagal cek Public IP");
    } finally {
      loadingPubIp = false;
    }
  }

  async function killPort(entry: PortEntry) {
    if (confirmKillPid !== entry.pid) {
      confirmKillPid = entry.pid;
      if (killTimer) clearTimeout(killTimer);
      killTimer = setTimeout(() => (confirmKillPid = null), 2500);
      return;
    }
    confirmKillPid = null;
    await safeInvoke("kill_process", { pid: entry.pid });
    ports = ports.filter((p) => p.pid !== entry.pid);
    onToast(`Killed :${entry.port} (${entry.process})`);
  }

  async function pickFromScreen() {
    if (pickingScreen) return;
    pickingScreen = true;
    try {
      if (onPickScreenColor) {
        const res = await onPickScreenColor();
        if (res && res.startsWith("#")) pushColor(res);
        return;
      }
      const nativeHex = await safeInvoke<string>("pick_screen_color");
      if (typeof nativeHex === "string" && nativeHex.startsWith("#")) {
        pushColor(nativeHex);
        return;
      }
      const EyeDropperCtor = (window as unknown as { EyeDropper?: new () => { open: () => Promise<{ sRGBHex: string }> } }).EyeDropper;
      if (EyeDropperCtor) {
        const res = await new EyeDropperCtor().open();
        if (res?.sRGBHex) pushColor(res.sRGBHex);
      } else {
        onToast("Screen picker butuh desktop / Chromium");
      }
    } catch {
      // cancelled
    } finally {
      pickingScreen = false;
    }
  }

  function stepPx(delta: number) {
    const n = Number(pxVal);
    const next = Math.max(0, (Number.isFinite(n) ? n : 16) + delta);
    pxVal = String(next);
  }

  function runDevGen(kind: "uuid" | "nano" | "epoch" | "iso") {
    devOut =
      kind === "uuid"
        ? genUuid()
        : kind === "nano"
          ? genNanoId(16)
          : kind === "epoch"
            ? String(Math.floor(Date.now() / 1000))
            : new Date().toISOString();
  }

  function swapCodec() {
    if (!codecResult.out || codecFmt === "jwt") return;
    codecInput = codecResult.out;
    codecDir = codecDir === "encode" ? "decode" : "encode";
  }

  async function runCrypto() {
    cryptoErr = "";
    cryptoOut = "";
    if (!cryptoKey.trim() || !cryptoInput.trim()) {
      cryptoErr = "Key & input required";
      return;
    }
    cryptoBusy = true;
    try {
      cryptoOut =
        cryptoDir === "encrypt"
          ? await aesEncrypt(cryptoInput, cryptoKey)
          : await aesDecrypt(cryptoInput, cryptoKey);
    } catch {
      cryptoErr = cryptoDir === "decrypt" ? "Wrong key or invalid ciphertext" : "Encrypt failed";
    } finally {
      cryptoBusy = false;
    }
  }

  function swapCrypto() {
    if (!cryptoOut) return;
    cryptoInput = cryptoOut;
    cryptoOut = "";
    cryptoErr = "";
    cryptoDir = cryptoDir === "encrypt" ? "decrypt" : "encrypt";
  }

  function runSecGen(kind: "pass16" | "pass24" | "hex32" | "b64key") {
    secOut =
      kind === "pass16"
        ? genPassword(16)
        : kind === "pass24"
          ? genPassword(24)
          : kind === "hex32"
            ? genHexSecret(16)
            : btoa(genHexSecret(16));
  }

  async function runHash() {
    if (!hashInput) {
      hashOut = "";
      return;
    }
    hashOut = await sha256Hex(hashInput);
  }

  async function runTool(cmd: string, label: string) {
    const ok = await safeInvoke("launch_tool", { cmd });
    onToast(ok === null ? `${label} (Desktop)` : `Opened ${label}`);
  }
</script>

<div class="tools-root">
  <div class="cat-bar">
    {#each [
      ["all", tr("tools.all")],
      ["net", tr("tools.net")],
      ["ui", tr("tools.ui")],
      ["dev", tr("tools.dev")],
      ["sec", tr("tools.sec")],
      ["sys", tr("tools.sys")],
    ] as [id, label]}
      <button
        type="button"
        class="cat-pill"
        class:active={cat === id}
        onclick={() => (cat = id as Category)}
      >{label}</button>
    {/each}
  </div>

  <div class="tools-scroll">
    {#if show("net")}
      <section class="sec-block">
        <div class="sec-head">
          <span>{tr("tools.sec.net")}</span>
          <span class="rxtx">{netSpeed || "↓0K ↑0K"}</span>
        </div>

        <div class="card">
          <div class="net-head">
            <span class="net-title">
              <span class="dot" class:on={connected}></span>
              <span>{connected ? wifiSsid : "Offline"}</span>
            </span>
            <span class="status-tag" class:good={connected}>{connected ? "Online" : "Down"}</span>
          </div>
          <div class="net-grid">
            <button type="button" class="mini-stat" onclick={() => void copyText(localIp, "localip")} title="Click to copy">
              <span class="k">Local IP</span>
              <span class="v">{copiedKey === "localip" ? "Copied ✓" : localIp}</span>
            </button>
            <button
              type="button"
              class="mini-stat"
              onclick={() => void checkPublicIp()}
              title={publicIp ? "Click to copy" : "Click to check"}
            >
              <span class="k">Public IP</span>
              <span class="v">{loadingPubIp ? "..." : copiedKey === "pubip" ? "Copied ✓" : publicIp || "Check"}</span>
            </button>
            <button type="button" class="mini-stat" onclick={() => void testPing()} title="Click to test ping">
              <span class="k">Ping</span>
              <span class="v ping">{pinging ? "..." : pingMs !== null ? `${pingMs} ms` : "Timeout"}</span>
            </button>
          </div>
        </div>

        <div class="card">
          <div class="sub-head">
            <span>{tr("tools.openPorts")} ({ports.length})</span>
            <button type="button" class="txt-btn" onclick={() => void refreshPorts()}>{tr("tools.refresh")}</button>
          </div>
          {#if ports.length === 0}
            <div class="empty-sm">No active dev ports</div>
          {:else}
            <div class="port-list">
              {#each ports as p (`${p.port}-${p.pid}`)}
                <div class="port-row">
                  <span class="port-num">:{p.port}</span>
                  <span class="port-proc">{p.process}</span>
                  <span class="port-pid">#{p.pid}</span>
                  <button
                    type="button"
                    class="kill-btn"
                    class:confirm={confirmKillPid === p.pid}
                    onclick={() => void killPort(p)}
                  >{confirmKillPid === p.pid ? "Kill?" : "×"}</button>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      </section>
    {/if}

    {#if show("ui")}
      <section class="sec-block">
        <div class="sec-head"><span>{tr("tools.sec.ui")}</span></div>

        <div class="card color-card">
          <div class="color-top">
            <div class="active-color">
              <span class="swatch" style:background={pickedColor}></span>
              <span class="hex-meta">
                <span class="k">Color ({colorFmt.toUpperCase()})</span>
                <span class="v">{colorDisplay}</span>
              </span>
            </div>

            <div class="pick-modes">
              <button
                type="button"
                class="mode-btn"
                onclick={() => void copyText(colorDisplay, "color")}
                title="Copy color"
              >{copiedKey === "color" ? "✓" : "Copy"}</button>

              <button
                type="button"
                class="mode-btn"
                onclick={() => (colorFmt = colorFmt === "hex" ? "rgb" : "hex")}
                title="Switch HEX / RGB"
              >{colorFmt === "hex" ? "RGB" : "HEX"}</button>

              <button
                type="button"
                class="mode-btn"
                class:busy={pickingScreen}
                onclick={() => void pickFromScreen()}
                title="Ambil warna dari layar"
              >
                <Icon name="eyedropper" size={11} color="#89b4fa" />
                <span>Screen</span>
              </button>

              <button
                type="button"
                class="mode-btn"
                class:active={pickerOpen}
                onclick={() => (pickerOpen = !pickerOpen)}
                title="Pilih dari color picker"
              >
                <Icon name="palette" size={11} color="#cba6f7" />
                <span>Picker</span>
              </button>
            </div>
          </div>

          {#if pickerOpen}
            <div class="inline-picker">
              <div
                class="sv-pad"
                bind:this={svEl}
                style:background={`hsl(${hue}, 100%, 50%)`}
                role="slider"
                tabindex="0"
                aria-label="Saturation and brightness"
                aria-valuenow={sat}
                onpointerdown={(e) => {
                  svDragging = true;
                  e.currentTarget.setPointerCapture(e.pointerId);
                  updateFromSvPointer(e);
                }}
                onpointermove={(e) => {
                  if (svDragging) updateFromSvPointer(e);
                }}
                onpointerup={() => {
                  if (svDragging) {
                    svDragging = false;
                    commitPickerColor();
                  }
                }}
              >
                <div class="sv-white"></div>
                <div class="sv-black"></div>
                <span class="sv-thumb" style:left={`${sat}%`} style:top={`${100 - val}%`}></span>
              </div>
              <div class="hue-row">
                <input
                  class="hue-slider"
                  type="range"
                  min="0"
                  max="359"
                  value={hue}
                  oninput={handleHueInput}
                  onchange={commitPickerColor}
                  aria-label="Hue"
                />
                <input
                  class="hex-input"
                  type="text"
                  maxlength="7"
                  value={hexDraft}
                  oninput={handleHexInput}
                  aria-label="Hex code"
                />
              </div>
            </div>
          {/if}

          <div class="recent-row">
            <span class="k">Recent</span>
            <div class="recent-list">
              {#each recentColors as c (c)}
                <button
                  type="button"
                  class="recent-dot"
                  class:selected={c.toUpperCase() === pickedColor.toUpperCase()}
                  style:background={c}
                  onclick={() => pushColor(c)}
                  title={`Select ${c}`}
                  aria-label={`Select color ${c}`}
                ></button>
              {/each}
            </div>
          </div>
        </div>

        <div class="card pxrem-row">
          <span class="k">PX → REM</span>
          <div class="px-stepper">
            <button type="button" class="px-step-btn" onclick={() => stepPx(-2)} aria-label="Decrease px">−</button>
            <input
              class="px-num"
              type="text"
              inputmode="numeric"
              bind:value={pxVal}
              aria-label="Pixels"
            />
            <button type="button" class="px-step-btn" onclick={() => stepPx(2)} aria-label="Increase px">+</button>
          </div>
          <span class="k">÷{basePx} =</span>
          <button type="button" class="out-chip" onclick={() => void copyText(remVal, "rem")}>
            {copiedKey === "rem" ? "Copied ✓" : remVal}
          </button>
        </div>
      </section>
    {/if}

    {#if show("dev")}
      <section class="sec-block">
        <div class="sec-head"><span>{tr("tools.sec.dev")}</span></div>

        <div class="card">
          <div class="chip-grid-4">
            <button type="button" class="act-btn" onclick={() => runDevGen("uuid")}>UUID v4</button>
            <button type="button" class="act-btn" onclick={() => runDevGen("nano")}>NanoID</button>
            <button type="button" class="act-btn" onclick={() => runDevGen("epoch")}>Unix</button>
            <button type="button" class="act-btn" onclick={() => runDevGen("iso")}>ISO</button>
          </div>
          {#if devOut}
            <div class="out-row">
              <span class="out-text mono">{devOut}</span>
              <button type="button" class="copy-sm" onclick={() => void copyText(devOut, "dev")}>
                {copiedKey === "dev" ? "✓" : "Copy"}
              </button>
            </div>
          {/if}
        </div>

        <div class="card">
          <div class="tool-bar">
            <div class="seg-mini">
              {#each [
                ["base64", "Base64"],
                ["url", "URL"],
                ["jwt", "JWT"],
                ["json", "JSON"],
              ] as [id, label]}
                <button
                  type="button"
                  class:active={codecFmt === id}
                  onclick={() => (codecFmt = id as typeof codecFmt)}
                >{label}</button>
              {/each}
            </div>
            {#if codecFmt !== "jwt"}
              <div class="seg-mini">
                <button
                  type="button"
                  class:active={codecDir === "encode"}
                  onclick={() => (codecDir = "encode")}
                >{codecFmt === "json" ? "Pretty" : "Encode"}</button>
                <button
                  type="button"
                  class:active={codecDir === "decode"}
                  onclick={() => (codecDir = "decode")}
                >{codecFmt === "json" ? "Minify" : "Decode"}</button>
              </div>
            {/if}
          </div>

          <input
            class="sm-input"
            type="text"
            placeholder={codecFmt === "jwt"
              ? "Paste JWT token (eyJ...)"
              : codecFmt === "json"
                ? "Paste JSON string..."
                : codecDir === "encode"
                  ? `Text to ${codecFmt.toUpperCase()} encode...`
                  : `${codecFmt.toUpperCase()} string to decode...`}
            bind:value={codecInput}
          />

          {#if codecResult.out || codecResult.badge}
            <div class="out-row">
              {#if codecResult.badge}
                <span class="badge" class:ok={codecResult.badge.ok}>{codecResult.badge.text}</span>
              {/if}
              <span class="out-text mono">{codecResult.out || "—"}</span>
              {#if codecResult.out && codecFmt !== "jwt"}
                <button type="button" class="swap-sm" onclick={swapCodec} title="Swap output to input">⇅</button>
              {/if}
              {#if codecResult.out}
                <button type="button" class="copy-sm" onclick={() => void copyText(codecResult.out, "codec")}>
                  {copiedKey === "codec" ? "✓" : "Copy"}
                </button>
              {/if}
            </div>
          {/if}
        </div>
      </section>
    {/if}

    {#if show("sec")}
      <section class="sec-block">
        <div class="sec-head"><span>{tr("tools.sec.sec")}</span></div>

        <div class="card">
          <div class="tool-bar">
            <span class="sub-lbl">AES-256-GCM</span>
            <div class="seg-mini">
              <button type="button" class:active={cryptoDir === "encrypt"} onclick={() => { cryptoDir = "encrypt"; cryptoErr = ""; }}>Encrypt</button>
              <button type="button" class:active={cryptoDir === "decrypt"} onclick={() => { cryptoDir = "decrypt"; cryptoErr = ""; }}>Decrypt</button>
            </div>
          </div>

          <input class="sm-input" type="password" placeholder="Secret key / passphrase..." bind:value={cryptoKey} />
          <div class="hash-row">
            <input
              class="sm-input"
              type="text"
              placeholder={cryptoDir === "encrypt" ? "Plaintext to encrypt..." : "Base64 ciphertext to decrypt..."}
              bind:value={cryptoInput}
            />
            <button type="button" class="run-btn" disabled={cryptoBusy} onclick={() => void runCrypto()}>
              {cryptoBusy ? "..." : cryptoDir === "encrypt" ? "Encrypt" : "Decrypt"}
            </button>
          </div>

          {#if cryptoErr}
            <div class="out-row">
              <span class="badge">{cryptoErr}</span>
            </div>
          {:else if cryptoOut}
            <div class="out-row">
              <span class="out-text mono">{cryptoOut}</span>
              <button type="button" class="swap-sm" onclick={swapCrypto} title="Move output to input">⇅</button>
              <button type="button" class="copy-sm" onclick={() => void copyText(cryptoOut, "crypto")}>
                {copiedKey === "crypto" ? "✓" : "Copy"}
              </button>
            </div>
          {/if}
        </div>

        <div class="card">
          <div class="chip-grid-4">
            <button type="button" class="act-btn" onclick={() => runSecGen("pass16")}>Pass 16</button>
            <button type="button" class="act-btn" onclick={() => runSecGen("pass24")}>Pass 24</button>
            <button type="button" class="act-btn" onclick={() => runSecGen("hex32")}>Hex 32</button>
            <button type="button" class="act-btn" onclick={() => runSecGen("b64key")}>B64 Key</button>
          </div>
          {#if secOut}
            <div class="out-row">
              <span class="out-text mono">{secOut}</span>
              <button type="button" class="copy-sm" onclick={() => void copyText(secOut, "sec")}>
                {copiedKey === "sec" ? "✓" : "Copy"}
              </button>
            </div>
          {/if}
        </div>

        <div class="card">
          <input
            class="sm-input"
            type="text"
            placeholder="Text to SHA-256..."
            bind:value={hashInput}
            oninput={() => void runHash()}
          />
          {#if hashOut}
            <div class="out-row">
              <span class="out-text mono">{hashOut}</span>
              <button type="button" class="copy-sm" onclick={() => void copyText(hashOut, "hash")}>
                {copiedKey === "hash" ? "✓" : "Copy"}
              </button>
            </div>
          {/if}
        </div>
      </section>
    {/if}

    {#if show("sys")}
      <section class="sec-block">
        <div class="sec-head"><span>{tr("tools.sec.sys")}</span></div>
        <div class="launch-grid">
          <button type="button" class="l-btn" onclick={() => void runTool("kitty", "Terminal")}>
            <Icon name="system" size={12} color="#89b4fa" />
            <span>Term</span>
          </button>
          <button type="button" class="l-btn" onclick={() => void runTool("btop", "btop")}>
            <Icon name="cpu" size={12} color="#a6e3a1" />
            <span>btop</span>
          </button>
          <button type="button" class="l-btn" onclick={() => void runTool("nautilus", "Files")}>
            <Icon name="shelf" size={12} color="#fab387" />
            <span>Files</span>
          </button>
          <button type="button" class="l-btn" onclick={() => void runTool("pavucontrol", "Audio")}>
            <Icon name="sliders" size={12} color="#cba6f7" />
            <span>Audio</span>
          </button>
        </div>
      </section>
    {/if}
  </div>
</div>

<style>
  .tools-root { display: flex; flex-direction: column; gap: 6px; height: 100%; min-height: 0; }

  .cat-bar { display: flex; align-items: center; gap: 4px; flex-shrink: 0; }
  .cat-pill {
    flex: 1; background: rgba(255, 255, 255, 0.06); border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 7px; padding: 3px 0; color: #9e9689; font: inherit; font-size: 9.5px; font-weight: 700;
    cursor: pointer; transition: background 120ms, color 120ms, border-color 120ms;
  }
  .cat-pill:hover { background: rgba(255, 255, 255, 0.12); color: #eae2d4; }
  .cat-pill.active {
    background: rgba(137, 180, 250, 0.22); border-color: rgba(137, 180, 250, 0.45); color: #89b4fa;
  }

  .tools-scroll {
    flex: 1; min-height: 0; overflow-y: auto; overflow-x: hidden;
    display: flex; flex-direction: column; gap: 8px; padding-right: 2px;
    scrollbar-width: thin; scrollbar-color: rgba(255, 255, 255, 0.18) transparent;
  }

  .sec-block { display: flex; flex-direction: column; gap: 5px; }
  .sec-head {
    display: flex; justify-content: space-between; align-items: center;
    font-size: 9px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: #9e9689;
    padding: 0 2px;
  }
  .rxtx { font-size: 9.5px; color: #eae2d4; font-variant-numeric: tabular-nums; text-transform: none; letter-spacing: 0; }

  .card {
    background: rgba(255, 255, 255, 0.07); border: 1px solid rgba(255, 255, 255, 0.09);
    border-radius: 9px; padding: 7px 9px; display: flex; flex-direction: column; gap: 6px;
  }

  .net-head { display: flex; justify-content: space-between; align-items: center; gap: 6px; }
  .net-title { display: inline-flex; align-items: center; gap: 6px; font-size: 10.5px; font-weight: 700; color: #94e2d5; }
  .dot { width: 6px; height: 6px; border-radius: 50%; background: #f38ba8; }
  .dot.on { background: #a6e3a1; box-shadow: 0 0 6px rgba(166, 227, 161, 0.6); }
  .status-tag { font-size: 9px; font-weight: 700; color: #f38ba8; }
  .status-tag.good { color: #a6e3a1; }

  .net-grid { display: grid; grid-template-columns: 1.1fr 1.1fr 0.8fr; gap: 5px; }
  .mini-stat {
    background: rgba(255, 255, 255, 0.06); border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 7px; padding: 4px 6px; text-align: left; color: inherit; font: inherit;
    display: flex; flex-direction: column; gap: 2px; cursor: pointer; transition: background 120ms;
    min-width: 0;
  }
  .mini-stat:hover { background: rgba(255, 255, 255, 0.13); }
  .k { font-size: 8.5px; color: #9e9689; line-height: 1; }
  .v { font-size: 9.5px; font-weight: 700; color: #eae2d4; font-variant-numeric: tabular-nums; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .v.ping { color: #89b4fa; }

  .sub-head { display: flex; justify-content: space-between; align-items: center; font-size: 9.5px; font-weight: 700; color: #c7c5d3; }
  .txt-btn { background: none; border: none; color: #89b4fa; font: inherit; font-size: 9px; font-weight: 700; cursor: pointer; padding: 0; }
  .empty-sm { font-size: 9.5px; color: #9e9689; text-align: center; padding: 4px 0; }
  .port-list { display: flex; flex-direction: column; gap: 4px; }
  .port-row {
    display: grid; grid-template-columns: 46px 1fr auto auto; align-items: center; gap: 6px;
    background: rgba(255, 255, 255, 0.05); border-radius: 6px; padding: 3px 6px; font-size: 9.5px;
  }
  .port-num { font-weight: 700; color: #a6e3a1; font-variant-numeric: tabular-nums; }
  .port-proc { color: #eae2d4; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .port-pid { font-size: 8.5px; color: #9e9689; font-variant-numeric: tabular-nums; }
  .kill-btn {
    background: rgba(243, 139, 168, 0.14); border: 1px solid rgba(243, 139, 168, 0.25);
    color: #f38ba8; border-radius: 5px; padding: 1px 6px; font: inherit; font-size: 9px; font-weight: 700; cursor: pointer;
  }
  .kill-btn.confirm { background: #f38ba8; color: #141314; }

  .color-top { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .active-color { display: flex; align-items: center; gap: 7px; min-width: 0; }
  .swatch {
    display: block; width: 22px; height: 22px; border-radius: 6px; flex-shrink: 0;
    border: 1px solid rgba(255, 255, 255, 0.28);
  }
  .hex-meta { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .pick-modes { display: flex; align-items: center; gap: 4px; flex-shrink: 0; }
  .mode-btn {
    position: relative; display: inline-flex; align-items: center; gap: 3px;
    background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 6px; padding: 3px 6px; color: #eae2d4; font: inherit;
    font-size: 9px; font-weight: 700; cursor: pointer; transition: background 120ms;
  }
  .mode-btn:hover { background: rgba(255, 255, 255, 0.16); }
  .mode-btn.active { background: rgba(203, 166, 247, 0.22); border-color: rgba(203, 166, 247, 0.45); color: #cba6f7; }
  .mode-btn.busy { opacity: 0.6; pointer-events: none; }

  .inline-picker { display: flex; flex-direction: column; gap: 6px; padding-top: 2px; }
  .sv-pad {
    position: relative; height: 74px; border-radius: 7px; overflow: hidden;
    cursor: crosshair; touch-action: none; border: 1px solid rgba(255, 255, 255, 0.16);
  }
  .sv-white { position: absolute; inset: 0; background: linear-gradient(to right, #fff, transparent); pointer-events: none; }
  .sv-black { position: absolute; inset: 0; background: linear-gradient(to top, #000, transparent); pointer-events: none; }
  .sv-thumb {
    position: absolute; width: 10px; height: 10px; border-radius: 50%;
    border: 2px solid #fff; box-shadow: 0 0 3px rgba(0, 0, 0, 0.8);
    transform: translate(-50%, -50%); pointer-events: none;
  }
  .hue-row { display: flex; align-items: center; gap: 6px; }
  .hue-slider {
    flex: 1; height: 8px; border-radius: 999px; appearance: none; outline: none; cursor: pointer;
    background: linear-gradient(to right, #f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00);
  }
  .hue-slider::-webkit-slider-thumb {
    appearance: none; width: 12px; height: 12px; border-radius: 50%;
    background: #fff; border: 1.5px solid #141314; cursor: pointer;
  }
  .hex-input {
    width: 66px; background: rgba(0, 0, 0, 0.34); border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 6px; padding: 3px 5px; color: #eae2d4; font-family: monospace;
    font-size: 9.5px; text-align: center; outline: none;
  }
  .hex-input:focus { border-color: #cba6f7; }

  .recent-row {
    display: flex; align-items: center; justify-content: space-between; gap: 6px;
    padding-top: 4px; border-top: 1px solid rgba(255, 255, 255, 0.08);
  }
  .recent-list { display: flex; align-items: center; gap: 5px; }
  .recent-dot {
    width: 14px; height: 14px; border-radius: 50%; padding: 0; cursor: pointer;
    border: 1.5px solid rgba(255, 255, 255, 0.22); transition: transform 120ms;
  }
  .recent-dot:hover { transform: scale(1.16); }
  .recent-dot.selected { border-color: #fff; box-shadow: 0 0 0 1.5px rgba(255, 255, 255, 0.35); }

  .pxrem-row { flex-direction: row; align-items: center; justify-content: space-between; gap: 6px; }
  .sm-input {
    width: 100%; min-width: 0; background: rgba(0, 0, 0, 0.28); border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 6px; padding: 4px 7px; color: #eae2d4; font: inherit; font-size: 9.5px; outline: none;
  }
  .sm-input:focus { border-color: rgba(137, 180, 250, 0.55); }
  .px-stepper {
    display: inline-flex; align-items: center;
    background: rgba(0, 0, 0, 0.34); border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 7px; overflow: hidden;
  }
  .px-step-btn {
    width: 22px; height: 22px; border: none; background: transparent;
    color: #9e9689; font: inherit; font-size: 12px; font-weight: 700; cursor: pointer;
    display: inline-flex; align-items: center; justify-content: center;
    transition: background 120ms, color 120ms;
  }
  .px-step-btn:hover { background: rgba(255, 255, 255, 0.12); color: #eae2d4; }
  .px-num {
    width: 34px; border: none; background: transparent; color: #eae2d4;
    font: inherit; font-size: 10px; font-weight: 700; text-align: center;
    font-variant-numeric: tabular-nums; outline: none; padding: 0;
  }
  .out-chip {
    background: rgba(137, 180, 250, 0.16); border: 1px solid rgba(137, 180, 250, 0.3);
    border-radius: 6px; padding: 3px 8px; color: #89b4fa; font: inherit; font-size: 9.5px; font-weight: 700; cursor: pointer;
  }

  .chip-grid-4 { display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px; }
  .tool-bar { display: flex; align-items: center; justify-content: space-between; gap: 6px; flex-wrap: wrap; }
  .sub-lbl { font-size: 9px; font-weight: 700; color: #cba6f7; }
  .seg-mini {
    display: inline-flex; gap: 2px; padding: 2px; border-radius: 7px;
    background: rgba(0, 0, 0, 0.34); border: 1px solid rgba(255, 255, 255, 0.08);
  }
  .seg-mini button {
    border: none; background: transparent; color: #9e9689; font: inherit; font-size: 8.5px; font-weight: 700;
    padding: 2px 6px; border-radius: 5px; cursor: pointer; transition: background 120ms, color 120ms;
  }
  .seg-mini button.active { background: rgba(137, 180, 250, 0.22); color: #89b4fa; }
  .hash-row { display: flex; align-items: center; gap: 5px; }
  .run-btn {
    flex-shrink: 0; background: rgba(203, 166, 247, 0.2); border: 1px solid rgba(203, 166, 247, 0.35);
    border-radius: 6px; padding: 4px 9px; color: #cba6f7; font: inherit; font-size: 9px; font-weight: 700; cursor: pointer;
  }
  .run-btn:hover { background: rgba(203, 166, 247, 0.32); }
  .swap-sm {
    flex-shrink: 0; background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 5px; padding: 2px 5px; color: #eae2d4; font: inherit; font-size: 9px; font-weight: 700; cursor: pointer;
  }
  .swap-sm:hover { background: rgba(255, 255, 255, 0.16); }
  .act-btn {
    background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 6px; padding: 4px 4px; color: #eae2d4; font: inherit; font-size: 9px; font-weight: 700;
    cursor: pointer; transition: background 120ms;
  }
  .act-btn:hover { background: rgba(255, 255, 255, 0.16); }

  .out-row {
    display: flex; align-items: center; gap: 6px;
    background: rgba(0, 0, 0, 0.24); border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 6px; padding: 3px 4px 3px 7px;
  }
  .out-text {
    flex: 1; min-width: 0; color: #94e2d5; font-size: 9px;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap; user-select: all;
  }
  .out-text.mono { font-family: monospace; font-size: 8.8px; }
  .copy-sm {
    flex-shrink: 0; background: rgba(137, 180, 250, 0.18); border: 1px solid rgba(137, 180, 250, 0.32);
    border-radius: 5px; padding: 2px 7px; color: #89b4fa; font: inherit; font-size: 8.5px; font-weight: 700; cursor: pointer;
  }
  .copy-sm:hover { background: rgba(137, 180, 250, 0.3); }

  .badge {
    flex-shrink: 0; padding: 1px 5px; border-radius: 4px; font-size: 8px; font-weight: 700;
    background: rgba(243, 139, 168, 0.2); color: #f38ba8;
  }
  .badge.ok { background: rgba(166, 227, 161, 0.2); color: #a6e3a1; }

  .launch-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 5px; }
  .l-btn {
    display: flex; align-items: center; justify-content: center; gap: 4px; padding: 7px 4px;
    background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 8px; color: #eae2d4; font: inherit; font-size: 9.5px; font-weight: 700;
    cursor: pointer; transition: background 120ms;
  }
  .l-btn:hover { background: rgba(255, 255, 255, 0.15); }
</style>
