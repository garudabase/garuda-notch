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
    playing: boolean;
    progress: number;
    has_player: boolean;
  };
  privacy: { mic_apps: string[]; cam_apps: string[] };
  caffeine: boolean;
}

export interface FastOsdState {
  volume: number;
  muted: boolean;
  brightness: number;
  caps_lock: boolean;
}

export interface UserSettings {
  notch_style: "black" | "theme";
  dnd: boolean;
}

export interface NotifPayload {
  id: number;
  app: string;
  summary: string;
  body: string;
}

export interface ClipItem {
  id: string;
  preview: string;
  is_binary: boolean;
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

export async function copyDroppedData(dt: DataTransfer | null): Promise<string | null> {
  if (!dt) return null;
  if (dt.files && dt.files.length > 0) {
    const file = dt.files[0];
    const dataUrl = await readFileAsDataUrl(file).catch(() => "");
    if (dataUrl) {
      const res = await safeInvoke<string>("copy_clipboard_data", {
        mime: file.type || "application/octet-stream",
        dataB64: dataUrl,
      });
      if (res) return res;
    }
  }
  const uriList = dt.getData("text/uri-list")?.trim();
  if (uriList) {
    const res = await safeInvoke<string>("copy_clipboard_path", { path: uriList });
    if (res) return res;
  }
  const text = dt.getData("text/plain");
  if (text) {
    const res = await safeInvoke<string>("copy_clipboard_text", { text });
    if (res) return res;
    await navigator.clipboard.writeText(text).catch(() => {});
    return "Text Copied!";
  }
  return null;
}
