import { invoke } from "@tauri-apps/api/core";

export interface SystemStats {
  cpu_percent: number;
  cpu_temp: number;
  cpu_name: string;
  ram_used_gb: number;
  ram_total_gb: number;
  ram_percent: number;
  disk_used_gb: number;
  disk_total_gb: number;
  disk_percent: number;
  net_speed: string;
  battery_percent: number;
  battery_status: string;
  os_name: string;
}

export interface NotchSnapshot {
  stats: SystemStats;
  audio: { volume: number; muted: boolean; brightness: number };
  connectivity: {
    wifi_ssid: string;
    bt_on: boolean;
    bt_device: string;
    power_profile: "balanced" | "performance" | "power-saver";
    dark_mode: boolean;
  };
  media: {
    title: string;
    artist: string;
    art_url: string;
    playing: boolean;
    progress: number;
    has_player: boolean;
  };
  privacy: { mic_apps: string[]; cam_apps: string[]; screen_share_apps: string[]; scratchpad_count: number };
  caffeine: boolean;
}

export interface WorkspaceInfo {
  idx: number;
  name: string;
  is_focused: boolean;
}

export interface WatchEvent {
  kind: "download" | "usb";
  title: string;
  path: string;
}

export interface FastOsdState {
  volume: number;
  muted: boolean;
  brightness: number;
  caps_lock: boolean;
  keyboard_layout: string;
  active_workspace: number;
  workspaces: WorkspaceInfo[];
}

export interface AppAudioStream {
  id: string;
  app: string;
  volume: number;
  muted: boolean;
}

export interface AudioDevice {
  name: string;
  description: string;
  is_default: boolean;
}

export interface AudioDevices {
  outputs: AudioDevice[];
  inputs: AudioDevice[];
}

export interface ProcInfo {
  pid: number;
  name: string;
  cpu: number;
  ram: number;
}

export interface DiskPart {
  mount: string;
  label: string;
  pct: number;
}

export interface ProcessMonitor {
  procs: ProcInfo[];
  disks: DiskPart[];
}

export interface DesktopApp {
  name: string;
  exec: string;
  icon: string;
  comment: string;
  keywords: string;
}

export interface FileEntry {
  name: string;
  path: string;
  is_dir: boolean;
}

export interface SystemThemePalette {
  source: string;
  primary: string;
  secondary: string;
  surface: string;
}

export interface SnippetItem {
  id: string;
  title: string;
  content: string;
  tags: string;
}

export interface AiChatMessage {
  role: "user" | "assistant";
  content: string;
}

export interface AiConversation {
  id: string;
  title: string;
  updated_at: string;
  messages: AiChatMessage[];
}

export type PillItemId =
  | "garuda"
  | "clock"
  | "cpu"
  | "ram"
  | "disk"
  | "battery"
  | "privacy"
  | "media"
  | "timer"
  | "dnd"
  | "caffeine"
  | "notif"
  | `plugin:${string}`;

export type PillMode = "always" | "auto" | "off";

export interface PillItemConfig {
  id: PillItemId;
  mode: PillMode;
}

export const DEFAULT_PILL_ITEMS: PillItemConfig[] = [
  { id: "garuda", mode: "always" },
  { id: "clock", mode: "always" },
  { id: "privacy", mode: "auto" },
  { id: "media", mode: "auto" },
  { id: "timer", mode: "auto" },
  { id: "dnd", mode: "auto" },
  { id: "caffeine", mode: "auto" },
  { id: "notif", mode: "auto" },
  { id: "battery", mode: "auto" },
  { id: "cpu", mode: "off" },
  { id: "ram", mode: "off" },
  { id: "disk", mode: "off" },
];

export function normalizePillItems(items?: PillItemConfig[], plugins?: PluginManifest[]): PillItemConfig[] {
  const pillPlugins = plugins
    ? plugins.filter((p) => p.enabled && (p.type === "pill" || p.type === "both"))
    : null;
  const activePlugIds = pillPlugins ? new Set(pillPlugins.map((p) => `plugin:${p.id}`)) : null;

  if (!Array.isArray(items) || items.length === 0) {
    const base = DEFAULT_PILL_ITEMS.map((item) => ({ ...item }));
    if (pillPlugins) {
      for (const p of pillPlugins) base.push({ id: `plugin:${p.id}`, mode: "always" });
    }
    return base;
  }
  const seen = new Set<string>();
  const validIds = new Set<string>(DEFAULT_PILL_ITEMS.map((i) => i.id));
  const out: PillItemConfig[] = [];
  for (const item of items) {
    if (!item || seen.has(item.id)) continue;
    const isPlug = typeof item.id === "string" && item.id.startsWith("plugin:");
    const allowed = isPlug ? (activePlugIds ? activePlugIds.has(item.id) : true) : validIds.has(item.id);
    if (allowed) {
      const mode: PillMode = item.mode === "always" || item.mode === "auto" || item.mode === "off" ? item.mode : "always";
      out.push({ id: item.id, mode });
      seen.add(item.id);
    }
  }
  for (const def of DEFAULT_PILL_ITEMS) {
    if (!seen.has(def.id)) out.push({ ...def });
  }
  if (pillPlugins) {
    for (const p of pillPlugins) {
      const pid: PillItemId = `plugin:${p.id}`;
      if (!seen.has(pid)) out.push({ id: pid, mode: "always" });
    }
  }
  return out;
}

export type LeftTabId = "calendar" | "agenda" | "notes" | "weather" | `plugin:${string}`;
export type RightTabId = "system" | "notif" | "actions" | "privacy" | "shelf" | "tools" | `plugin:${string}`;
export type ActionItemId = "power" | "caffeine" | "theme" | "shot" | "clip" | "mixer" | "dnd" | "prefs" | `plugin:${string}`;
export type LauncherModeId = "apps" | "emoji" | "translate" | "clipboard" | "files";

export interface TabItemConfig<T extends string = string> {
  id: T;
  visible: boolean;
}

export const DEFAULT_LAUNCHER_MODES: TabItemConfig<LauncherModeId>[] = [
  { id: "apps", visible: true },
  { id: "emoji", visible: true },
  { id: "translate", visible: true },
  { id: "clipboard", visible: true },
  { id: "files", visible: true },
];

export const DEFAULT_LEFT_TABS: TabItemConfig<LeftTabId>[] = [
  { id: "calendar", visible: true },
  { id: "agenda", visible: true },
  { id: "notes", visible: true },
  { id: "weather", visible: true },
];

export const DEFAULT_RIGHT_TABS: TabItemConfig<RightTabId>[] = [
  { id: "system", visible: true },
  { id: "notif", visible: true },
  { id: "actions", visible: true },
  { id: "privacy", visible: true },
  { id: "shelf", visible: true },
  { id: "tools", visible: true },
];

export const DEFAULT_ACTION_ITEMS: TabItemConfig<ActionItemId>[] = [
  { id: "power", visible: true },
  { id: "caffeine", visible: true },
  { id: "theme", visible: true },
  { id: "shot", visible: true },
  { id: "clip", visible: true },
  { id: "mixer", visible: true },
  { id: "dnd", visible: true },
  { id: "prefs", visible: true },
];

function normalizeTabList<T extends string>(
  defaults: TabItemConfig<T>[],
  items?: TabItemConfig<T>[],
  pluginIds?: T[],
): TabItemConfig<T>[] {
  const activePlugSet = pluginIds ? new Set<string>(pluginIds) : null;
  if (!Array.isArray(items) || items.length === 0) {
    const base = defaults.map((t) => ({ ...t }));
    if (pluginIds) {
      for (const pid of pluginIds) base.push({ id: pid, visible: true });
    }
    return base;
  }
  const valid = new Set<string>(defaults.map((d) => d.id));
  const seen = new Set<string>();
  const out: TabItemConfig<T>[] = [];
  for (const item of items) {
    if (!item || seen.has(item.id)) continue;
    const isPlug = typeof item.id === "string" && item.id.startsWith("plugin:");
    const allowed = isPlug ? (activePlugSet ? activePlugSet.has(item.id) : true) : valid.has(item.id);
    if (allowed) {
      out.push({ id: item.id, visible: item.visible !== false });
      seen.add(item.id);
    }
  }
  for (const def of defaults) {
    if (!seen.has(def.id)) out.push({ ...def });
  }
  if (pluginIds) {
    for (const pid of pluginIds) {
      if (!seen.has(pid)) out.push({ id: pid, visible: true });
    }
  }
  if (!out.some((t) => t.visible) && out.length > 0) {
    out[0].visible = true;
  }
  return out;
}

export const normalizeLeftTabs = (items?: TabItemConfig<LeftTabId>[], plugins?: PluginManifest[]) => {
  const plugIds = plugins
    ? plugins.filter((p) => p.enabled && p.type === "tab" && p.tab_side === "left").map((p) => `plugin:${p.id}` as LeftTabId)
    : undefined;
  return normalizeTabList(DEFAULT_LEFT_TABS, items, plugIds);
};

export const normalizeRightTabs = (items?: TabItemConfig<RightTabId>[], plugins?: PluginManifest[]) => {
  const plugIds = plugins
    ? plugins.filter((p) => p.enabled && p.type === "tab" && p.tab_side !== "left").map((p) => `plugin:${p.id}` as RightTabId)
    : undefined;
  return normalizeTabList(DEFAULT_RIGHT_TABS, items, plugIds);
};

export const normalizeActionItems = (items?: TabItemConfig<ActionItemId>[], plugins?: PluginManifest[]) => {
  const plugIds = plugins
    ? plugins.filter((p) => p.enabled && p.type === "action").map((p) => `plugin:${p.id}` as ActionItemId)
    : undefined;
  return normalizeTabList(DEFAULT_ACTION_ITEMS, items, plugIds);
};

export const normalizeLauncherModes = (items?: TabItemConfig<LauncherModeId>[]) =>
  normalizeTabList(DEFAULT_LAUNCHER_MODES, items);

export interface UserSettings {
  language: "en" | "id";
  notch_placement: "docked" | "floating";
  notch_style: "black" | "theme";
  accent_sync: boolean;
  accent_color: string;
  dnd: boolean;
  anim_speed: "snappy" | "balanced" | "smooth";
  notch_scale: "compact" | "standard" | "wide";
  hover_delay_ms: number;
  osd_duration_ms: number;
  osd_bar_width: number;
  gesture_middle: boolean;
  gesture_wheel: boolean;
  media_osd: boolean;
  privacy_osd: boolean;
  workspace_osd: boolean;
  battery_osd: boolean;
  bt_osd: boolean;
  watcher_osd: boolean;
  clock_timezone: string;
  auto_location_sync: boolean;
  weather_enabled: boolean;
  weather_city: string;
  weather_lat: number;
  weather_lon: number;
  muted_apps: string[];
  target_monitor: string;
  terminal_app: string;
  pill_items: PillItemConfig[];
  left_tabs: TabItemConfig<LeftTabId>[];
  right_tabs: TabItemConfig<RightTabId>[];
  action_items: TabItemConfig<ActionItemId>[];
  launcher_modes: TabItemConfig<LauncherModeId>[];
  launcher_calc: boolean;
  launcher_actions: boolean;
  launcher_terminal: boolean;
  launcher_web: boolean;
  launcher_snippets: boolean;
  ai_enabled: boolean;
  ai_provider: "gemini" | "openai";
  ai_api_key: string;
  ai_base_url: string;
  ai_model: string;
}

export const DEFAULT_SETTINGS: UserSettings = {
  language: "en",
  notch_placement: "docked",
  notch_style: "black",
  accent_sync: true,
  accent_color: "#89b4fa",
  dnd: false,
  anim_speed: "balanced",
  notch_scale: "standard",
  hover_delay_ms: 130,
  osd_duration_ms: 1800,
  osd_bar_width: 180,
  gesture_middle: true,
  gesture_wheel: true,
  media_osd: true,
  privacy_osd: true,
  workspace_osd: true,
  battery_osd: true,
  bt_osd: true,
  watcher_osd: true,
  clock_timezone: "local",
  auto_location_sync: false,
  weather_enabled: true,
  weather_city: "Jakarta",
  weather_lat: -6.2088,
  weather_lon: 106.8456,
  muted_apps: [],
  target_monitor: "Auto",
  terminal_app: "kitty",
  pill_items: DEFAULT_PILL_ITEMS.map((item) => ({ ...item })),
  left_tabs: DEFAULT_LEFT_TABS.map((t) => ({ ...t })),
  right_tabs: DEFAULT_RIGHT_TABS.map((t) => ({ ...t })),
  action_items: DEFAULT_ACTION_ITEMS.map((a) => ({ ...a })),
  launcher_modes: DEFAULT_LAUNCHER_MODES.map((m) => ({ ...m })),
  launcher_calc: true,
  launcher_actions: true,
  launcher_terminal: true,
  launcher_web: true,
  launcher_snippets: true,
  ai_enabled: false,
  ai_provider: "gemini",
  ai_api_key: "",
  ai_base_url: "https://api.openai.com/v1",
  ai_model: "gemini-2.5-flash",
};

export interface NotifPayload {
  id: number;
  app: string;
  icon: string;
  summary: string;
  body: string;
}

export interface ClipItem {
  id: string;
  preview: string;
  is_binary: boolean;
  thumb?: string;
}

export interface AgendaItem {
  id: number;
  date: string;
  time: string;
  title: string;
  done: boolean;
  color: string;
}

export interface WifiNetwork {
  ssid: string;
  signal: number;
  active: boolean;
  secure: boolean;
}

export interface BtDevice {
  mac: string;
  name: string;
  connected: boolean;
}

export interface CliOsdPayload {
  text: string;
  icon: string;
  color: string;
  duration: number;
  image?: string;
}

export interface CliProgressPayload {
  progress: number;
  label: string;
  icon: string;
  color: string;
  duration: number;
}

export interface PluginManifest {
  id: string;
  name: string;
  type: "pill" | "launcher" | "both" | "tab" | "action" | "shelf" | string;
  exec: string;
  interval_ms: number;
  prefix: string;
  description: string;
  enabled: boolean;
  on_click?: string | null;
  tab_side?: "left" | "right" | string;
  tab_label?: string;
  icon?: string;
  dynamic_menu?: boolean;
  dir: string;
}

export interface PluginShelfAction {
  plugin_id: string;
  action_id: string;
  label: string;
  color: string;
  icon: string;
}

export interface PluginTabData {
  title: string;
  subtitle: string;
  items: PluginLauncherItem[];
}

export interface PluginPillState {
  id: string;
  name: string;
  text: string;
  icon: string;
  color: string;
  tooltip: string;
  visible: boolean;
  clickable: boolean;
}

export interface PluginLauncherItem {
  title: string;
  subtitle: string;
  badge: string;
  color: string;
  copy: string;
  exec: string;
  url: string;
}

export async function safeInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T | null> {
  try {
    return await invoke<T>(cmd, args);
  } catch {
    return null;
  }
}

function readFileAsDataUrl(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result ?? ""));
    reader.onerror = () => reject(new Error("read failed"));
    reader.readAsDataURL(file);
  });
}

const IMG_EXT_RE = /\.(png|jpe?g|webp|gif|avif|bmp|svg)(\?|#|$)/i;

function firstUri(uriList: string): string {
  return uriList
    .split(/\r?\n/)
    .map((l) => l.trim())
    .find((l) => l.length > 0 && !l.startsWith("#")) ?? "";
}

function extractHtmlImgSrc(html: string, baseUri: string): string | null {
  if (!/<img\b/i.test(html)) return null;
  const match = html.match(/<img\b[^>]*?\bsrc=["']([^"']+)["']/i);
  const raw = match?.[1]?.trim().replace(/&amp;/g, "&");
  if (!raw) return null;
  if (raw.startsWith("data:image/") || raw.startsWith("http://") || raw.startsWith("https://") || raw.startsWith("file://")) {
    return raw;
  }
  if (baseUri.startsWith("http://") || baseUri.startsWith("https://")) {
    try {
      return new URL(raw, baseUri).href;
    } catch {
      return null;
    }
  }
  return null;
}

export async function copyDroppedData(dt: DataTransfer | null, onProgress?: (msg: string) => void): Promise<string | null> {
  if (!dt) return null;
  if (dt.files && dt.files.length > 0) {
    const file = dt.files[0];
    onProgress?.(file.type.startsWith("image/") ? "Copying Image..." : "Copying File...");
    const dataUrl = await readFileAsDataUrl(file).catch(() => "");
    if (dataUrl) {
      const res = await safeInvoke<string>("copy_clipboard_data", {
        mime: file.type || "application/octet-stream",
        dataB64: dataUrl,
      });
      if (res) return res;
    }
  }

  const uri = firstUri(dt.getData("text/uri-list") ?? "");
  const html = dt.getData("text/html") ?? "";
  const imgSrc = extractHtmlImgSrc(html, uri);

  if (imgSrc) {
    if (imgSrc.startsWith("data:image/")) {
      const mime = imgSrc.slice(5).split(";")[0] || "image/png";
      onProgress?.("Copying Image...");
      const res = await safeInvoke<string>("copy_clipboard_data", { mime, dataB64: imgSrc });
      if (res) return res;
    } else if (imgSrc.startsWith("http://") || imgSrc.startsWith("https://")) {
      onProgress?.("Copying Image...");
      const res = await safeInvoke<string>("copy_clipboard_image_url", { url: imgSrc });
      if (res) return res;
    } else if (imgSrc.startsWith("file://")) {
      const res = await safeInvoke<string>("copy_clipboard_path", { path: imgSrc });
      if (res) return res;
    }
  }

  if (uri) {
    if (uri.startsWith("file://") || uri.startsWith("/")) {
      const res = await safeInvoke<string>("copy_clipboard_path", { path: uri });
      if (res) return res;
    } else if ((uri.startsWith("http://") || uri.startsWith("https://")) && IMG_EXT_RE.test(uri)) {
      onProgress?.("Copying Image...");
      const res = await safeInvoke<string>("copy_clipboard_image_url", { url: uri });
      if (res) return res;
    }
  }

  const text = dt.getData("text/plain") || uri;
  if (text) {
    const trimmed = text.trim();
    if ((trimmed.startsWith("http://") || trimmed.startsWith("https://")) && !/\s/.test(trimmed) && IMG_EXT_RE.test(trimmed)) {
      onProgress?.("Copying Image...");
      const imgRes = await safeInvoke<string>("copy_clipboard_image_url", { url: trimmed });
      if (imgRes) return imgRes;
    }
    const res = await safeInvoke<string>("copy_clipboard_text", { text });
    if (res) return res;
    await navigator.clipboard.writeText(text).catch(() => {});
    return "Text Copied!";
  }
  return null;
}
