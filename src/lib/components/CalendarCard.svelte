<script lang="ts">
  import { onMount } from "svelte";
  import {
    DEFAULT_LEFT_TABS,
    normalizeLeftTabs,
    safeInvoke,
    type AgendaItem,
    type LeftTabId,
    type PluginManifest,
    type TabItemConfig,
  } from "../ipc";
  import { ICON_PATHS, type IconName } from "../icons/paths";
  import Icon from "./Icon.svelte";
  import PluginTabView from "./PluginTabView.svelte";
  import WeatherTab, { type WeatherData } from "./WeatherTab.svelte";
  import { t, type Lang } from "../i18n";

  interface Props {
    items: AgendaItem[];
    tabConfig?: TabItemConfig<LeftTabId>[];
    plugins?: PluginManifest[];
    lang?: Lang;
    weatherEnabled?: boolean;
    weatherCity?: string;
    weatherLat?: number;
    weatherLon?: number;
    onChange: (next: AgendaItem[]) => void;
  }

  let {
    items,
    tabConfig = DEFAULT_LEFT_TABS,
    plugins = [],
    lang = "en",
    weatherEnabled = true,
    weatherCity = "Jakarta",
    weatherLat = -6.2088,
    weatherLon = 106.8456,
    onChange,
  }: Props = $props();

  let weather = $state<WeatherData | null>(null);
  let wxLoading = $state(false);
  let lastWeatherKey = "";

  async function loadWeather(force = false) {
    if (!weatherEnabled) return;
    const key = `${weatherLat.toFixed(2)},${weatherLon.toFixed(2)}`;
    const cacheKey = `garuda-notch-wx4:${key}`;
    if (!force && typeof localStorage !== "undefined") {
      try {
        const raw = localStorage.getItem(cacheKey);
        if (raw) {
          const parsed = JSON.parse(raw) as WeatherData;
          if (Date.now() - parsed.ts < 20 * 60 * 1000 && Array.isArray(parsed.hourly)) {
            weather = parsed;
            return;
          }
        }
      } catch {}
    }
    wxLoading = true;
    try {
      const res = await fetch(
        `https://api.open-meteo.com/v1/forecast?latitude=${weatherLat}&longitude=${weatherLon}&current=temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code&hourly=temperature_2m,weather_code&daily=temperature_2m_max,temperature_2m_min,weather_code&timezone=auto&forecast_days=4`,
      );
      const data = (await res.json()) as {
        current?: {
          time?: string;
          temperature_2m?: number;
          apparent_temperature?: number;
          relative_humidity_2m?: number;
          wind_speed_10m?: number;
          weather_code?: number;
        };
        hourly?: {
          time?: string[];
          temperature_2m?: number[];
          weather_code?: number[];
        };
        daily?: {
          time?: string[];
          temperature_2m_max?: number[];
          temperature_2m_min?: number[];
          weather_code?: number[];
        };
      };
      if (typeof data.current?.temperature_2m === "number") {
        const curPrefix = (data.current.time ?? "").slice(0, 13);
        const hTimes = data.hourly?.time ?? [];
        const startIdx = Math.max(0, hTimes.findIndex((t) => t.slice(0, 13) > curPrefix));
        const hourly = hTimes.slice(startIdx, startIdx + 4).map((t, offset) => {
          const i = startIdx + offset;
          return {
            hour: t.slice(11, 16),
            temp: Math.round(data.hourly?.temperature_2m?.[i] ?? 0),
            code: data.hourly?.weather_code?.[i] ?? 0,
          };
        });
        const times = data.daily?.time ?? [];
        const forecast = [1, 2, 3].flatMap((idx) => {
          const iso = times[idx];
          if (!iso) return [];
          const d = new Date(`${iso}T12:00:00`);
          const day = d.toLocaleDateString("en-US", { weekday: "short" });
          return [{
            day,
            min: Math.round(data.daily?.temperature_2m_min?.[idx] ?? 0),
            max: Math.round(data.daily?.temperature_2m_max?.[idx] ?? 0),
            code: data.daily?.weather_code?.[idx] ?? 0,
          }];
        });
        weather = {
          temp: Math.round(data.current.temperature_2m),
          feels: Math.round(data.current.apparent_temperature ?? data.current.temperature_2m),
          humidity: Math.round(data.current.relative_humidity_2m ?? 0),
          wind: Math.round(data.current.wind_speed_10m ?? 0),
          code: data.current.weather_code ?? 0,
          min: Math.round(data.daily?.temperature_2m_min?.[0] ?? data.current.temperature_2m),
          max: Math.round(data.daily?.temperature_2m_max?.[0] ?? data.current.temperature_2m),
          hourly,
          forecast,
          ts: Date.now(),
        };
        if (typeof localStorage !== "undefined") {
          localStorage.setItem(cacheKey, JSON.stringify(weather));
        }
      }
    } catch {} finally {
      wxLoading = false;
    }
  }

  $effect(() => {
    const key = `${weatherEnabled}:${weatherLat.toFixed(2)},${weatherLon.toFixed(2)}`;
    if (weatherEnabled && key !== lastWeatherKey) {
      lastWeatherKey = key;
      void loadWeather(false);
    }
  });

  const MONTHS = [
    "January", "February", "March", "April", "May", "June",
    "July", "August", "September", "October", "November", "December",
  ];
  const SHORT_MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
  const WEEKDAYS = ["M", "T", "W", "T", "F", "S", "S"];
  const COLORS = ["#89b4fa", "#cba6f7", "#94e2d5", "#fab387", "#f5c2e7", "#a6e3a1"];

  function fmtDate(y: number, m: number, d: number): string {
    return `${y}-${String(m + 1).padStart(2, "0")}-${String(d).padStart(2, "0")}`;
  }

  const LEFT_TAB_KEY = "garuda-notch-left-tab-id";
  const visibleTabs = $derived.by(() => {
    const list = normalizeLeftTabs(tabConfig, plugins).filter((t) => t.visible && (t.id !== "weather" || weatherEnabled));
    return list.length > 0 ? list : [{ id: "calendar" as LeftTabId, visible: true }];
  });

  function resolveLeftIcon(name?: string): IconName {
    if (name && Object.prototype.hasOwnProperty.call(ICON_PATHS, name)) return name as IconName;
    return "plugin";
  }

  function loadLeftTab(): LeftTabId {
    if (typeof localStorage === "undefined") return "calendar";
    const raw = localStorage.getItem(LEFT_TAB_KEY) as LeftTabId | null;
    if (raw === "calendar" || raw === "agenda" || raw === "notes" || raw === "weather" || raw?.startsWith("plugin:")) {
      return raw === "weather" && !weatherEnabled ? "calendar" : raw;
    }
    return "calendar";
  }

  const today = new Date();
  let viewYear = $state(today.getFullYear());
  let viewMonth = $state(today.getMonth());
  let selectedDate = $state(fmtDate(today.getFullYear(), today.getMonth(), today.getDate()));
  let pageId = $state<LeftTabId>(loadLeftTab());

  $effect(() => {
    if (!visibleTabs.some((t) => t.id === pageId)) {
      pageId = visibleTabs[0].id;
      return;
    }
    if (typeof localStorage !== "undefined") {
      localStorage.setItem(LEFT_TAB_KEY, pageId);
    }
  });
  let slideDir = $state<"next" | "prev">("next");
  let newTime = $state("09:00");
  let newTitle = $state("");
  let noteText = $state(
    typeof localStorage !== "undefined" ? localStorage.getItem("garuda-notch-notes") ?? "" : "",
  );
  let noteStatus = $state("");
  let noteFileInput: HTMLInputElement | undefined = $state();
  let noteSaveTimer: ReturnType<typeof setTimeout> | undefined;
  let lastSwipe = 0;

  function updateNote(val: string) {
    noteText = val;
    if (typeof localStorage !== "undefined") {
      localStorage.setItem("garuda-notch-notes", val);
    }
    if (noteSaveTimer) clearTimeout(noteSaveTimer);
    noteSaveTimer = setTimeout(() => {
      void safeInvoke("save_notes", { content: val });
    }, 350);
  }

  async function saveNoteNow() {
    const res = await safeInvoke("save_notes", { content: noteText });
    if (res === null && typeof document !== "undefined") {
      const blob = new Blob([noteText], { type: "text/plain;charset=utf-8" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = "garuda-notch-notes.txt";
      a.click();
      URL.revokeObjectURL(url);
    }
    noteStatus = "Saved ✓";
    setTimeout(() => (noteStatus = ""), 1600);
  }

  async function openNoteExternal() {
    const res = await safeInvoke("open_notes_file");
    if (res === null) {
      noteFileInput?.click();
    }
  }

  function handleNoteFilePick(e: Event) {
    const file = (e.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    void file.text().then((txt) => updateNote(txt));
  }

  onMount(() => {
    void safeInvoke<string>("get_notes").then((txt) => {
      if (txt !== null) noteText = txt;
    });
    const onLeftStep = (e: Event) => {
      const delta = (e as CustomEvent<number>).detail || 1;
      const total = visibleTabs.length;
      const cur = Math.max(0, visibleTabs.findIndex((t) => t.id === pageId));
      pageId = visibleTabs[(cur + delta + total) % total].id;
    };
    window.addEventListener("garuda-notch:left-tab-step", onLeftStep);
    return () => window.removeEventListener("garuda-notch:left-tab-step", onLeftStep);
  });

  interface DayCell {
    day: number;
    dateKey: string;
    inMonth: boolean;
    isToday: boolean;
    hasAgenda: boolean;
  }

  const agendaDates = $derived(new Set(items.map((i) => i.date)));
  const dayItems = $derived(
    items
      .filter((i) => i.date === selectedDate)
      .slice()
      .sort((a, b) => a.time.localeCompare(b.time)),
  );

  const selectedLabel = $derived.by(() => {
    const [y, m, d] = selectedDate.split("-").map(Number);
    return `${SHORT_MONTHS[(m || 1) - 1]} ${d}, ${y}`;
  });

  const cells = $derived.by((): DayCell[] => {
    const firstDay = new Date(viewYear, viewMonth, 1).getDay();
    const startOffset = (firstDay + 6) % 7;
    const daysInMonth = new Date(viewYear, viewMonth + 1, 0).getDate();
    const daysInPrev = new Date(viewYear, viewMonth, 0).getDate();
    const now = new Date();
    const out: DayCell[] = [];

    for (let i = startOffset - 1; i >= 0; i--) {
      const d = daysInPrev - i;
      const pm = viewMonth === 0 ? 11 : viewMonth - 1;
      const py = viewMonth === 0 ? viewYear - 1 : viewYear;
      const key = fmtDate(py, pm, d);
      out.push({ day: d, dateKey: key, inMonth: false, isToday: false, hasAgenda: agendaDates.has(key) });
    }
    for (let d = 1; d <= daysInMonth; d++) {
      const isToday = viewYear === now.getFullYear() && viewMonth === now.getMonth() && d === now.getDate();
      const key = fmtDate(viewYear, viewMonth, d);
      out.push({ day: d, dateKey: key, inMonth: true, isToday, hasAgenda: agendaDates.has(key) });
    }
    const rem = 42 - out.length;
    for (let n = 1; n <= rem; n++) {
      const nm = viewMonth === 11 ? 0 : viewMonth + 1;
      const ny = viewMonth === 11 ? viewYear + 1 : viewYear;
      const key = fmtDate(ny, nm, n);
      out.push({ day: n, dateKey: key, inMonth: false, isToday: false, hasAgenda: agendaDates.has(key) });
    }
    return out;
  });

  function prevMonth() {
    slideDir = "prev";
    if (viewMonth === 0) { viewMonth = 11; viewYear--; } else viewMonth--;
  }

  function nextMonth() {
    slideDir = "next";
    if (viewMonth === 11) { viewMonth = 0; viewYear++; } else viewMonth++;
  }

  function pickDay(cell: DayCell) {
    selectedDate = cell.dateKey;
    if (visibleTabs.some((t) => t.id === "agenda")) pageId = "agenda";
  }

  function addItem(e: SubmitEvent) {
    e.preventDefault();
    const title = newTitle.trim();
    if (!title) return;
    const color = COLORS[items.length % COLORS.length];
    onChange([
      ...items,
      { id: Date.now(), date: selectedDate, time: newTime || "09:00", title, done: false, color },
    ]);
    newTitle = "";
  }

  function toggleDone(id: number) {
    onChange(items.map((i) => (i.id === id ? { ...i, done: !i.done } : i)));
  }

  function removeItem(id: number) {
    onChange(items.filter((i) => i.id !== id));
  }

  function shiftDay(delta: number) {
    const [y, m, d] = selectedDate.split("-").map(Number);
    const next = new Date(y, (m || 1) - 1, (d || 1) + delta);
    slideDir = delta > 0 ? "next" : "prev";
    selectedDate = fmtDate(next.getFullYear(), next.getMonth(), next.getDate());
    viewYear = next.getFullYear();
    viewMonth = next.getMonth();
  }

  function handleTabWheel(e: WheelEvent) {
    const d = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    if (Math.abs(d) < 10) return;
    e.preventDefault();
    e.stopPropagation();
    const now = Date.now();
    if (now - lastSwipe < 220) return;
    lastSwipe = now;
    const total = visibleTabs.length;
    const cur = Math.max(0, visibleTabs.findIndex((t) => t.id === pageId));
    pageId = visibleTabs[(cur + (d > 0 ? 1 : -1) + total) % total].id;
  }

  function handleWheel(e: WheelEvent) {
    const isHoriz = Math.abs(e.deltaX) > Math.abs(e.deltaY) || e.shiftKey;
    if (!isHoriz) return;
    const now = Date.now();
    if (now - lastSwipe < 220) return;
    e.preventDefault();
    const dx = e.shiftKey ? e.deltaY : e.deltaX;
    if (dx === 0) return;
    lastSwipe = now;
    if (pageId === "agenda") shiftDay(dx > 0 ? 1 : -1);
    else if (pageId === "calendar" && dx > 0) nextMonth();
    else if (pageId === "calendar") prevMonth();
  }
</script>

<section class="cal" onwheel={handleWheel} aria-label={pageId === "calendar" ? "Calendar" : pageId === "agenda" ? "Agenda" : pageId === "notes" ? "Notes" : "Weather"}>
  <nav class="cal-tabs" onwheel={handleTabWheel}>
    {#each visibleTabs as tab (tab.id)}
      {#if tab.id === "calendar"}
        <button class:active={pageId === "calendar"} onclick={() => (pageId = "calendar")} aria-label="Calendar">
          <Icon name="calendar" size={12} />{#if pageId === "calendar"}<span>{t(lang, "tab.calendar")}</span>{/if}
        </button>
      {:else if tab.id === "agenda"}
        <button class:active={pageId === "agenda"} onclick={() => (pageId = "agenda")} aria-label="Agenda">
          <Icon name="agenda" size={12} />{#if pageId === "agenda"}<span>{t(lang, "tab.agenda")}</span>{/if}
        </button>
      {:else if tab.id === "notes"}
        <button class:active={pageId === "notes"} onclick={() => (pageId = "notes")} aria-label="Notes">
          <Icon name="notes" size={12} />{#if pageId === "notes"}<span>{t(lang, "tab.notes")}</span>{/if}
        </button>
      {:else if tab.id === "weather"}
        <button class:active={pageId === "weather"} onclick={() => (pageId = "weather")} aria-label="Weather">
          <Icon name="cloud" size={12} />{#if pageId === "weather"}<span>{t(lang, "tab.weather")}</span>{:else if weather}<span>{weather.temp}°</span>{/if}
        </button>
      {:else if tab.id.startsWith("plugin:")}
        {@const pMeta = plugins.find((p) => `plugin:${p.id}` === tab.id)}
        <button class:active={pageId === tab.id} onclick={() => (pageId = tab.id)} aria-label={pMeta?.tab_label || pMeta?.name || "Plugin"}>
          <Icon name={resolveLeftIcon(pMeta?.icon)} size={12} />{#if pageId === tab.id}<span>{pMeta?.tab_label || pMeta?.name || tab.id.slice(7)}</span>{/if}
        </button>
      {/if}
    {/each}
    {#if pageId === "agenda" && selectedDate !== fmtDate(today.getFullYear(), today.getMonth(), today.getDate())}
      <button class="today-btn" onclick={() => { const t = new Date(); selectedDate = fmtDate(t.getFullYear(), t.getMonth(), t.getDate()); }}>Today</button>
    {/if}
  </nav>

  {#if pageId === "calendar"}
    <div class="cal-body">
      <div class="cal-nav">
        <button onclick={prevMonth} aria-label="Previous month">‹</button>
        <span>{MONTHS[viewMonth]} {viewYear}</span>
        <button onclick={nextMonth} aria-label="Next month">›</button>
      </div>

      <div class="cal-viewport">
        {#key `${viewYear}-${viewMonth}`}
          <div class="cal-grid" class:from-right={slideDir === "next"} class:from-left={slideDir === "prev"}>
            {#each WEEKDAYS as wd}
              <div class="wd">{wd}</div>
            {/each}
            {#each cells as cell}
              <button
                type="button"
                class="day"
                class:muted={!cell.inMonth}
                class:today={cell.isToday}
                class:selected={cell.dateKey === selectedDate && !cell.isToday}
                onclick={() => pickDay(cell)}
              >
                <span>{cell.day}</span>
                {#if cell.hasAgenda}<i class="dot"></i>{/if}
              </button>
            {/each}
          </div>
        {/key}
      </div>
    </div>
  {:else if pageId === "agenda"}
    <div class="agenda-wrap">
      <div class="cal-nav">
        <button onclick={() => shiftDay(-1)} aria-label="Previous day">‹</button>
        <span>{selectedLabel}</span>
        <button onclick={() => shiftDay(1)} aria-label="Next day">›</button>
      </div>

      <form class="add-row" onsubmit={addItem}>
        <input class="time-in" type="time" bind:value={newTime} aria-label="Time" />
        <input class="title-in" type="text" placeholder="Add agenda..." bind:value={newTitle} aria-label="Agenda title" />
        <button class="add-btn" type="submit" aria-label="Add">+</button>
      </form>

      {#key selectedDate}
      <div
        class="agenda-items"
        class:from-right={slideDir === "next"}
        class:from-left={slideDir === "prev"}
        onwheel={(e) => { if (Math.abs(e.deltaY) > Math.abs(e.deltaX) && !e.shiftKey) e.stopPropagation(); }}
      >
        {#if dayItems.length === 0}
          <div class="empty">No events for {selectedLabel}</div>
        {:else}
          {#each dayItems as item (item.id)}
            <div class="agenda-item" class:done={item.done}>
              <span class="agenda-bar" style:background={item.color}></span>
              <button type="button" class="agenda-main" onclick={() => toggleDone(item.id)}>
                <div class="agenda-title">{item.title}</div>
                <div class="agenda-sub">{item.time}</div>
              </button>
              <button type="button" class="del-btn" onclick={() => removeItem(item.id)} aria-label="Delete">
                <Icon name="close" size={9} />
              </button>
            </div>
          {/each}
        {/if}
      </div>
      {/key}
    </div>
  {:else if pageId === "notes"}
    <div class="notes-wrap">
      <textarea
        class="notes-area"
        placeholder="Quick scratchpad... (auto-saved)"
        value={noteText}
        oninput={(e) => updateNote(e.currentTarget.value)}
      ></textarea>
      <div class="notes-foot">
        <span>{noteStatus || `${noteText.length} chars`}</span>
        <div class="note-acts">
          <button type="button" class="note-btn" onclick={openNoteExternal}>Open</button>
          <button type="button" class="note-btn save" onclick={saveNoteNow}>Save</button>
          {#if noteText.length > 0}
            <button type="button" class="clear-note" onclick={() => updateNote("")}>Clear</button>
          {/if}
        </div>
        <input bind:this={noteFileInput} type="file" accept=".txt,.md,text/plain" hidden onchange={handleNoteFilePick} />
      </div>
    </div>
  {:else if pageId.startsWith("plugin:")}
    {@const pMeta = plugins.find((p) => `plugin:${p.id}` === pageId)}
    <div class="notes-wrap" style="overflow-y:auto;">
      <PluginTabView pluginId={pageId.slice(7)} fallbackTitle={pMeta?.tab_label || pMeta?.name || pageId.slice(7)} />
    </div>
  {:else}
    <WeatherTab {weather} city={weatherCity} loading={wxLoading} {lang} onRefresh={() => void loadWeather(true)} />
  {/if}
</section>

<style>
  .cal {
    width: 208px; flex-shrink: 0;
    background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 12px; padding: 10px 12px; display: flex; flex-direction: column; gap: 8px;
  }
  .cal-tabs {
    display: flex; align-items: center; gap: 2px;
    padding: 3px; border-radius: 10px;
    background: rgba(0, 0, 0, 0.34); border: 1px solid rgba(255, 255, 255, 0.08);
  }
  .cal-tabs button {
    display: flex; align-items: center; justify-content: center; gap: 4px;
    background: transparent; border: none;
    color: #9e9689; padding: 4px 6px; border-radius: 7px; cursor: pointer;
    font: inherit; font-size: 10.5px; transition: transform 160ms cubic-bezier(0.34, 1.56, 0.64, 1), background 140ms, color 140ms, padding 160ms cubic-bezier(0.34, 1.4, 0.64, 1), box-shadow 140ms;
  }
  .cal-tabs button:hover { background: rgba(255, 255, 255, 0.08); color: #eae2d4; }
  .cal-tabs button:active { transform: scale(0.94); }
  .cal-tabs button.active {
    background: rgba(255, 255, 255, 0.14); color: #eae2d4; font-weight: 700; padding: 4px 8px;
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.35), inset 0 0 0 1px rgba(255, 255, 255, 0.12);
  }
  .cal-tabs button.today-btn { margin-left: auto; padding: 2px 7px; font-size: 9px; color: #89b4fa; background: rgba(137, 180, 250, 0.14); }

  .cal-body, .agenda-wrap, .notes-wrap { display: flex; flex-direction: column; gap: 7px; flex: 1; min-height: 0; animation: slideUp 170ms cubic-bezier(0.22, 1, 0.36, 1); }
  .notes-area {
    flex: 1; width: 100%; box-sizing: border-box; resize: none;
    background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 8px; padding: 7px 8px; color: #eae2d4; font: inherit; font-size: 10px; line-height: 1.45; outline: none;
  }
  .notes-area:focus { border-color: rgba(137, 180, 250, 0.5); }
  .notes-foot { display: flex; justify-content: space-between; align-items: center; font-size: 9px; color: #9e9689; }
  .note-acts { display: flex; align-items: center; gap: 6px; }
  .note-btn { background: rgba(255, 255, 255, 0.08); border: none; border-radius: 5px; padding: 2px 6px; color: #eae2d4; font: inherit; font-size: 9px; cursor: pointer; }
  .note-btn:hover { background: rgba(255, 255, 255, 0.16); }
  .note-btn.save { color: #a6e3a1; background: rgba(166, 227, 161, 0.14); }
  .clear-note { background: none; border: none; padding: 0; color: #f38ba8; font: inherit; font-size: 9px; cursor: pointer; }
  @keyframes slideUp { from { opacity: 0; transform: translateY(6px); } to { opacity: 1; transform: translateY(0); } }

  .cal-nav { display: flex; align-items: center; justify-content: space-between; font-size: 11px; font-weight: 700; }
  .cal-nav button { background: transparent; border: none; color: #d0c8ba; width: 22px; height: 22px; border-radius: 6px; cursor: pointer; font-size: 14px; line-height: 1; }
  .cal-nav button:hover { background: rgba(255, 255, 255, 0.14); }
  .cal-viewport { overflow: hidden; }
  .cal-grid { display: grid; grid-template-columns: repeat(7, 1fr); gap: 3px; text-align: center; font-size: 10px; }
  .cal-grid.from-right, .agenda-items.from-right { animation: slideFromRight 170ms cubic-bezier(0.22, 1, 0.36, 1); }
  .cal-grid.from-left, .agenda-items.from-left { animation: slideFromLeft 170ms cubic-bezier(0.22, 1, 0.36, 1); }
  @keyframes slideFromRight { from { opacity: 0; transform: translateX(18px); } to { opacity: 1; transform: translateX(0); } }
  @keyframes slideFromLeft { from { opacity: 0; transform: translateX(-18px); } to { opacity: 1; transform: translateX(0); } }

  .wd { color: #9e9689; font-weight: 700; padding-bottom: 2px; }
  .day {
    position: relative; height: 24px; padding: 0; border: none; background: transparent;
    display: flex; align-items: center; justify-content: center; border-radius: 6px;
    color: #eae2d4; font: inherit; font-size: 10px; cursor: pointer;
  }
  .day:hover { background: rgba(255, 255, 255, 0.12); }
  .day.muted { color: rgba(234, 226, 212, 0.35); }
  .day.selected { border: 1px solid rgba(137, 180, 250, 0.55); }
  .day.today { background: linear-gradient(135deg, #89b4fa, #cba6f7); color: #11111b; font-weight: 700; }
  .dot { position: absolute; bottom: 2px; width: 4px; height: 4px; border-radius: 50%; background: #fab387; }
  .day.today .dot { background: #11111b; }

  .add-row { display: flex; gap: 4px; }
  .time-in, .title-in {
    background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 6px; color: #eae2d4; font: inherit; font-size: 9px; padding: 4px 5px; outline: none;
  }
  .time-in { width: 52px; flex-shrink: 0; color-scheme: dark; }
  .title-in { flex: 1; min-width: 0; }
  .time-in:focus, .title-in:focus { border-color: #89b4fa; }
  .add-btn { width: 22px; flex-shrink: 0; border: none; border-radius: 6px; background: rgba(137, 180, 250, 0.25); color: #89b4fa; font: inherit; font-weight: 700; cursor: pointer; }
  .add-btn:hover { background: rgba(137, 180, 250, 0.38); }

  .agenda-items { display: flex; flex-direction: column; gap: 5px; flex: 1; overflow-y: auto; padding-right: 1px; }
  .empty { margin: auto; font-size: 9px; color: #9e9689; text-align: center; }
  .agenda-item {
    display: flex; align-items: center; gap: 6px; padding: 5px 7px; border-radius: 7px;
    background: rgba(255, 255, 255, 0.06); border: 1px solid rgba(255, 255, 255, 0.08);
  }
  .agenda-item.done { opacity: 0.48; }
  .agenda-item.done .agenda-title { text-decoration: line-through; }
  .agenda-bar { width: 3px; height: 20px; border-radius: 999px; flex-shrink: 0; }
  .agenda-main { flex: 1; min-width: 0; background: none; border: none; padding: 0; text-align: left; color: inherit; font: inherit; cursor: pointer; }
  .agenda-title { font-size: 10px; font-weight: 700; color: #eae2d4; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .agenda-sub { font-size: 9px; color: #9e9689; }
  .del-btn { background: none; border: none; color: #9e9689; padding: 2px; cursor: pointer; display: inline-flex; }
  .del-btn:hover { color: #f38ba8; }
</style>
