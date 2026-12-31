use std::sync::atomic::AtomicBool;

use tokio::sync::Mutex;

use crate::hotkeys::HotkeyRuntimeStatus;
use crate::templates::{DocumentCounter, TemplateStore};
use crate::wordcraft::{ControlClient, LaunchConfig, WordCraftLauncher};

pub struct AppState {
    pub client: ControlClient,
    pub launcher: WordCraftLauncher,
    pub launch_config: Mutex<LaunchConfig>,
    pub templates: Mutex<TemplateStore>,
    pub counter: Mutex<DocumentCounter>,
    pub shortcuts_enabled: AtomicBool,
    pub ai_enabled: AtomicBool,
    pub hotkey_status: Mutex<HotkeyRuntimeStatus>,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        Self {
            client: ControlClient::new(),
            launcher: WordCraftLauncher::new(),
            launch_config: Mutex::new(LaunchConfig::default()),
            templates: Mutex::new(TemplateStore::load()),
            counter: Mutex::new(DocumentCounter::default()),
            shortcuts_enabled: AtomicBool::new(true),
            ai_enabled: AtomicBool::new(false),
            hotkey_status: Mutex::new(HotkeyRuntimeStatus {
                enabled: true,
                is_wayland: crate::hotkeys::is_wayland_session(),
                registered_count: 0,
                failed_keys: vec![],
            }),
        }
    }
}
