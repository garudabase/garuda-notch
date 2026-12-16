<script lang="ts">
  import Icon from "./Icon.svelte";
  import { t, type I18nKey, type Lang } from "../i18n";

  export interface WeatherData {
    temp: number;
    feels: number;
    humidity: number;
    wind: number;
    code: number;
    min: number;
    max: number;
    hourly: Array<{ hour: string; temp: number; code: number }>;
    forecast: Array<{ day: string; min: number; max: number; code: number }>;
    ts: number;
  }

  interface Props {
    weather: WeatherData | null;
    city: string;
    loading: boolean;
    lang?: Lang;
    onRefresh: () => void;
  }

  let { weather, city, loading, lang = "en", onRefresh }: Props = $props();
  const tr = (k: I18nKey) => t(lang, k);
  let mode = $state<"hourly" | "daily">("hourly");

  function wxKind(code: number): "sun" | "partly" | "cloud" | "fog" | "rain" | "snow" | "storm" {
    if (code === 0) return "sun";
    if (code <= 2) return "partly";
    if (code === 3) return "cloud";
    if (code <= 48) return "fog";
    if (code <= 67 || (code >= 80 && code <= 82)) return "rain";
    if (code <= 77) return "snow";
    return "storm";
  }

  function wxLabel(code: number): string {
    const k = wxKind(code);
    if (k === "sun") return tr("wx.sun");
    if (k === "partly") return tr("wx.partly");
    if (k === "cloud") return tr("wx.cloud");
    if (k === "fog") return tr("wx.fog");
    if (k === "rain") return tr("wx.rain");
    if (k === "snow") return tr("wx.snow");
    return tr("wx.storm");
  }

  const mood = $derived(weather ? wxKind(weather.code) : "partly");
</script>

{#snippet wxIcon(code: number, size: number)}
  {@const kind = wxKind(code)}
  <svg width={size} height={size} viewBox="0 0 24 24" fill="none" aria-hidden="true">
    {#if kind === "sun"}
      <circle cx="12" cy="12" r="5" fill="#f9e2af" />
      <path d="M12 2v2.2M12 19.8V22M4.93 4.93l1.56 1.56M17.51 17.51l1.56 1.56M2 12h2.2M19.8 12H22M4.93 19.07l1.56-1.56M17.51 6.49l1.56-1.56" stroke="#f9e2af" stroke-width="2" stroke-linecap="round" />
    {:else if kind === "partly"}
      <circle cx="9" cy="9" r="4" fill="#f9e2af" />
      <path d="M9 2.5V4M3.5 9H5M5.1 5.1l1.1 1.1M12.9 5.1l-1.1 1.1" stroke="#f9e2af" stroke-width="1.6" stroke-linecap="round" />
      <path d="M8.5 18.5h8.2a3.3 3.3 0 0 0 .4-6.57A4.5 4.5 0 0 0 8.5 11a3.8 3.8 0 0 0 0 7.5Z" fill="#e6edf7" />
    {:else if kind === "cloud" || kind === "fog"}
      <path d="M7 17.5h10a3.5 3.5 0 0 0 .5-6.96A4.8 4.8 0 0 0 8.2 9.4 4.1 4.1 0 0 0 7 17.5Z" fill="#cdd6f4" />
      {#if kind === "fog"}
        <path d="M5 20.5h14" stroke="#94e2d5" stroke-width="1.7" stroke-linecap="round" />
      {/if}
    {:else if kind === "rain" || kind === "snow"}
      <path d="M6.5 14.5h10.8a3.2 3.2 0 0 0 .4-6.37A4.5 4.5 0 0 0 9 7.2a3.8 3.8 0 0 0-2.5 7.3Z" fill="#bac2de" />
      {#if kind === "rain"}
        <path d="M8.5 17.5l-1 3M12.5 17.5l-1 3M16.5 17.5l-1 3" stroke="#74c7ec" stroke-width="1.8" stroke-linecap="round" />
      {:else}
        <circle cx="8.5" cy="18.5" r="1.1" fill="#e6edf7" />
        <circle cx="12.5" cy="19.5" r="1.1" fill="#e6edf7" />
        <circle cx="16.5" cy="18.5" r="1.1" fill="#e6edf7" />
      {/if}
    {:else}
      <path d="M6.5 14h10.8a3.2 3.2 0 0 0 .4-6.37A4.5 4.5 0 0 0 9 6.7a3.8 3.8 0 0 0-2.5 7.3Z" fill="#a6adc8" />
      <polygon points="13 14.5 9.5 19 12 19 11 22.5 15 17.5 12.5 17.5" fill="#f9e2af" />
    {/if}
  </svg>
{/snippet}

<div class="wx-card" class:sunny={mood === "sun" || mood === "partly"} class:rainy={mood === "rain" || mood === "storm"}>
  <div class="wx-top">
    <div class="loc-col">
      <span class="city">{city}</span>
      {#if weather}
        <span class="hl">H:{weather.max}° · L:{weather.min}°</span>
      {/if}
    </div>
    <div class="acts">
      <button class="pill-btn" onclick={() => (mode = mode === "hourly" ? "daily" : "hourly")}>
        {mode === "hourly" ? tr("wx.hourly") : tr("wx.daily")}
      </button>
      <button class="ico-btn" onclick={onRefresh} title={tr("tools.refresh")} aria-label="Refresh weather">
        <Icon name="reboot" size={11} />
      </button>
    </div>
  </div>

  <div class="hero">
    <div class="hero-left">
      <span class="temp">{weather ? `${weather.temp}°` : "--°"}</span>
      <span class="cond">{weather ? wxLabel(weather.code) : (loading ? tr("wx.updating") : tr("wx.offline"))}</span>
    </div>
    {#if weather}
      <div class="hero-ico">{@render wxIcon(weather.code, 38)}</div>
    {/if}
  </div>

  {#if weather}
    <div class="meta-line">
      <span>{tr("wx.feels")} {weather.feels}°</span>
      <span>·</span>
      <span>{weather.humidity}%</span>
      <span>·</span>
      <span>{weather.wind} km/h</span>
    </div>
  {/if}

  <div class="strip">
    {#if weather && mode === "hourly" && weather.hourly.length > 0}
      <div class="h-grid">
        {#each weather.hourly as hr (hr.hour)}
          <div class="h-col">
            <span class="h-time">{hr.hour.slice(0, 2)}</span>
            {@render wxIcon(hr.code, 16)}
            <span class="h-temp">{hr.temp}°</span>
          </div>
        {/each}
      </div>
    {:else if weather && weather.forecast.length > 0}
      <div class="d-list">
        {#each weather.forecast as fc (fc.day)}
          <div class="d-row">
            <span class="d-day">{fc.day}</span>
            {@render wxIcon(fc.code, 14)}
            <span class="d-min">{fc.min}°</span>
            <div class="d-bar"><span></span></div>
            <span class="d-max">{fc.max}°</span>
          </div>
        {/each}
      </div>
    {:else}
      <div class="empty">Open-Meteo</div>
    {/if}
  </div>
</div>

<style>
  .wx-card {
    flex: 1; min-height: 0; border-radius: 10px; padding: 8px 10px;
    display: flex; flex-direction: column; justify-content: space-between; gap: 5px;
    background: linear-gradient(155deg, rgba(48, 72, 118, 0.55), rgba(24, 30, 52, 0.72));
    border: 1px solid rgba(137, 180, 250, 0.18);
    animation: slideUp 170ms cubic-bezier(0.22, 1, 0.36, 1);
  }
  .wx-card.sunny {
    background: linear-gradient(155deg, rgba(56, 98, 158, 0.58), rgba(45, 58, 92, 0.7));
    border-color: rgba(249, 226, 175, 0.22);
  }
  .wx-card.rainy {
    background: linear-gradient(155deg, rgba(44, 66, 96, 0.65), rgba(20, 26, 42, 0.8));
    border-color: rgba(116, 199, 236, 0.22);
  }
  @keyframes slideUp { from { opacity: 0; transform: translateY(6px); } to { opacity: 1; transform: translateY(0); } }

  .wx-top { display: flex; justify-content: space-between; align-items: flex-start; gap: 6px; }
  .loc-col { min-width: 0; display: flex; flex-direction: column; }
  .city { font-size: 11px; font-weight: 700; color: #f4f1ea; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .hl { font-size: 9px; color: rgba(234, 226, 212, 0.72); }

  .acts { display: flex; align-items: center; gap: 4px; flex-shrink: 0; }
  .pill-btn, .ico-btn {
    height: 20px; border: none; border-radius: 6px; cursor: pointer;
    background: rgba(255, 255, 255, 0.12); color: #eae2d4; font: inherit; font-size: 9px; font-weight: 700;
    display: inline-flex; align-items: center; justify-content: center;
  }
  .pill-btn { padding: 0 7px; }
  .ico-btn { width: 20px; }
  .pill-btn:hover, .ico-btn:hover { background: rgba(255, 255, 255, 0.22); }

  .hero { display: flex; align-items: center; justify-content: space-between; padding: 1px 0; }
  .hero-left { display: flex; flex-direction: column; }
  .temp { font-size: 30px; font-weight: 700; line-height: 0.95; color: #ffffff; letter-spacing: -1px; }
  .cond { font-size: 10.5px; font-weight: 600; color: rgba(255, 255, 255, 0.86); margin-top: 3px; }
  .hero-ico { filter: drop-shadow(0 4px 10px rgba(0, 0, 0, 0.3)); }

  .meta-line { display: flex; align-items: center; gap: 5px; font-size: 9px; color: rgba(234, 226, 212, 0.74); }

  .strip {
    background: rgba(0, 0, 0, 0.24); border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 9px; padding: 6px 7px;
  }
  .h-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px; }
  .h-col { display: flex; flex-direction: column; align-items: center; gap: 3px; }
  .h-time { font-size: 9px; color: rgba(234, 226, 212, 0.72); font-weight: 600; }
  .h-temp { font-size: 10px; color: #ffffff; font-weight: 700; }

  .d-list { display: flex; flex-direction: column; gap: 4px; }
  .d-row { display: grid; grid-template-columns: 26px 16px 22px 1fr 22px; align-items: center; gap: 4px; font-size: 9.5px; }
  .d-day { font-weight: 700; color: #eae2d4; }
  .d-min { color: rgba(234, 226, 212, 0.68); text-align: right; }
  .d-bar { height: 4px; border-radius: 999px; background: rgba(255, 255, 255, 0.14); overflow: hidden; }
  .d-bar span { display: block; width: 72%; height: 100%; margin-left: 16%; border-radius: 999px; background: linear-gradient(90deg, #89b4fa, #f9e2af); }
  .d-max { color: #ffffff; font-weight: 700; text-align: right; }
  .empty { font-size: 9.5px; color: #9e9689; text-align: center; padding: 6px 0; }
</style>
