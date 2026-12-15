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

export async function safeInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T | null> {
  try {
    return await invoke<T>(cmd, args);
  } catch {
    return null;
  }
}
