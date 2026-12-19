use serde::{Deserialize, Serialize};

#[derive(Serialize, Clone)]
pub struct SystemStats {
    pub cpu_percent: u32,
    pub cpu_temp: u32,
    pub cpu_name: String,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub ram_percent: u32,
    pub disk_used_gb: f64,
    pub disk_total_gb: f64,
    pub disk_percent: u32,
    pub net_speed: String,
    pub battery_percent: u32,
    pub battery_status: String,
    pub os_name: String,
}

#[derive(Serialize, Clone)]
pub struct AudioBrightnessState {
    pub volume: u32,
    pub muted: bool,
    pub brightness: u32,
}

#[derive(Serialize, Clone)]
pub struct WorkspaceInfo {
    pub idx: u32,
    pub name: String,
    pub is_focused: bool,
}

#[derive(Serialize, Clone)]
pub struct WatchEvent {
    pub kind: String,
    pub title: String,
    pub path: String,
}

#[derive(Serialize, Clone)]
pub struct FastOsdState {
    pub volume: u32,
    pub muted: bool,
    pub brightness: u32,
    pub caps_lock: bool,
    pub keyboard_layout: String,
    pub active_workspace: u32,
    pub workspaces: Vec<WorkspaceInfo>,
}

#[derive(Serialize, Clone)]
pub struct ConnectivityState {
    pub wifi_ssid: String,
    pub bt_on: bool,
    pub bt_device: String,
    pub power_profile: String,
    pub dark_mode: bool,
}

#[derive(Serialize, Clone)]
pub struct MediaState {
    pub title: String,
    pub artist: String,
    pub art_url: String,
    pub playing: bool,
    pub progress: f64,
    pub has_player: bool,
}

#[derive(Serialize, Clone)]
pub struct AppAudioStream {
    pub id: String,
    pub app: String,
    pub volume: u32,
    pub muted: bool,
}

#[derive(Serialize, Clone)]
pub struct AudioDevice {
    pub name: String,
    pub description: String,
    pub is_default: bool,
}

#[derive(Serialize, Clone)]
pub struct AudioDevices {
    pub outputs: Vec<AudioDevice>,
    pub inputs: Vec<AudioDevice>,
}

#[derive(Serialize, Clone)]
pub struct ProcInfo {
    pub pid: u32,
    pub name: String,
    pub cpu: f32,
    pub ram: f64,
}

#[derive(Serialize, Clone)]
pub struct DiskPart {
    pub mount: String,
    pub label: String,
    pub pct: u32,
}

#[derive(Serialize, Clone)]
pub struct ProcessMonitor {
    pub procs: Vec<ProcInfo>,
    pub disks: Vec<DiskPart>,
}

#[derive(Serialize, Clone)]
pub struct PrivacyState {
    pub mic_apps: Vec<String>,
    pub cam_apps: Vec<String>,
    pub screen_share_apps: Vec<String>,
    pub scratchpad_count: u32,
}

#[derive(Serialize, Clone)]
pub struct NotchSnapshot {
    pub stats: SystemStats,
    pub audio: AudioBrightnessState,
    pub connectivity: ConnectivityState,
    pub media: MediaState,
    pub privacy: PrivacyState,
    pub caffeine: bool,
}

#[derive(Serialize, Clone)]
pub struct PortEntry {
    pub port: u16,
    pub pid: u32,
    pub process: String,
}

#[derive(Serialize, Clone)]
pub struct DesktopApp {
    pub name: String,
    pub exec: String,
    pub icon: String,
    pub comment: String,
    pub keywords: String,
}

#[derive(Serialize, Clone)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
}

#[derive(Serialize, Clone)]
pub struct SystemThemePalette {
    pub source: String,
    pub primary: String,
    pub secondary: String,
    pub surface: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SnippetItem {
    pub id: String,
    pub title: String,
    pub content: String,
    #[serde(default)]
    pub tags: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct AiChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct AiConversation {
    pub id: String,
    pub title: String,
    pub updated_at: String,
    pub messages: Vec<AiChatMessage>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct PillItemConfig {
    pub id: String,
    pub mode: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct TabItemConfig {
    pub id: String,
    pub visible: bool,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct UserSettings {
    pub language: String,
    pub notch_placement: String,
    pub notch_style: String,
    pub accent_sync: bool,
    pub accent_color: String,
    pub dnd: bool,
    pub anim_speed: String,
    pub notch_scale: String,
    pub hover_delay_ms: u32,
    pub osd_duration_ms: u32,
    pub osd_bar_width: u32,
    pub gesture_middle: bool,
    pub gesture_wheel: bool,
    pub media_osd: bool,
    pub privacy_osd: bool,
    pub workspace_osd: bool,
    pub battery_osd: bool,
    pub bt_osd: bool,
    pub watcher_osd: bool,
    pub clock_timezone: String,
    pub auto_location_sync: bool,
    pub weather_enabled: bool,
    pub weather_city: String,
    pub weather_lat: f64,
    pub weather_lon: f64,
    pub muted_apps: Vec<String>,
    pub target_monitor: String,
    pub terminal_app: String,
    pub pill_items: Vec<PillItemConfig>,
    pub left_tabs: Vec<TabItemConfig>,
    pub right_tabs: Vec<TabItemConfig>,
    pub action_items: Vec<TabItemConfig>,
    pub launcher_modes: Vec<TabItemConfig>,
    pub launcher_calc: bool,
    pub launcher_actions: bool,
    pub launcher_terminal: bool,
    pub launcher_web: bool,
    pub launcher_snippets: bool,
    pub ai_enabled: bool,
    pub ai_provider: String,
    pub ai_api_key: String,
    pub ai_base_url: String,
    pub ai_model: String,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            language: "en".to_string(),
            notch_placement: "docked".to_string(),
            notch_style: "black".to_string(),
            accent_sync: true,
            accent_color: "#89b4fa".to_string(),
            dnd: false,
            anim_speed: "balanced".to_string(),
            notch_scale: "standard".to_string(),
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
            clock_timezone: "local".to_string(),
            auto_location_sync: false,
            weather_enabled: true,
            weather_city: "Jakarta".to_string(),
            weather_lat: -6.2088,
            weather_lon: 106.8456,
            muted_apps: Vec::new(),
            target_monitor: "Auto".to_string(),
            terminal_app: "kitty".to_string(),
            pill_items: Vec::new(),
            left_tabs: Vec::new(),
            right_tabs: Vec::new(),
            action_items: Vec::new(),
            launcher_modes: Vec::new(),
            launcher_calc: true,
            launcher_actions: true,
            launcher_terminal: true,
            launcher_web: true,
            launcher_snippets: true,
            ai_enabled: false,
            ai_provider: "gemini".to_string(),
            ai_api_key: String::new(),
            ai_base_url: "https://api.openai.com/v1".to_string(),
            ai_model: "gemini-2.5-flash".to_string(),
        }
    }
}

#[derive(Serialize, Clone)]
pub struct NotifPayload {
    pub id: u64,
    pub app: String,
    pub icon: String,
    pub summary: String,
    pub body: String,
}

#[derive(Serialize, Clone)]
pub struct ClipItem {
    pub id: String,
    pub preview: String,
    pub is_binary: bool,
    pub thumb: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct AgendaItem {
    pub id: u64,
    pub date: String,
    pub time: String,
    pub title: String,
    pub done: bool,
    pub color: String,
}

#[derive(Serialize, Clone)]
pub struct WifiNetwork {
    pub ssid: String,
    pub signal: u32,
    pub active: bool,
    pub secure: bool,
}

#[derive(Serialize, Clone)]
pub struct BtDevice {
    pub mac: String,
    pub name: String,
    pub connected: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ShelfItem {
    pub id: u64,
    pub kind: String,
    pub label: String,
    pub payload: String,
    pub mime: Option<String>,
    #[serde(default)]
    pub thumb: Option<String>,
    pub time: String,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub plugin_type: String,
    pub exec: String,
    pub interval_ms: u64,
    pub prefix: String,
    pub description: String,
    pub enabled: bool,
    pub on_click: Option<String>,
    pub tab_side: String,
    pub tab_label: String,
    pub icon: String,
    pub dynamic_menu: bool,
    #[serde(skip_deserializing)]
    pub dir: String,
}

impl Default for PluginManifest {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            plugin_type: "pill".to_string(),
            exec: String::new(),
            interval_ms: 5000,
            prefix: String::new(),
            description: String::new(),
            enabled: true,
            on_click: None,
            tab_side: "right".to_string(),
            tab_label: String::new(),
            icon: "plugin".to_string(),
            dynamic_menu: false,
            dir: String::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct PluginShelfAction {
    pub plugin_id: String,
    pub action_id: String,
    pub label: String,
    pub color: String,
    pub icon: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct PluginTabData {
    pub title: String,
    pub subtitle: String,
    pub items: Vec<PluginLauncherItem>,
}

#[derive(Serialize, Clone)]
pub struct PluginPillState {
    pub id: String,
    pub name: String,
    pub text: String,
    pub icon: String,
    pub color: String,
    pub tooltip: String,
    pub visible: bool,
    pub clickable: bool,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct PluginLauncherItem {
    pub title: String,
    pub subtitle: String,
    pub badge: String,
    pub color: String,
    pub copy: String,
    pub exec: String,
    pub url: String,
}
