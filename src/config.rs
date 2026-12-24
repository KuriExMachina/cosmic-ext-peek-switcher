use cosmic_config::cosmic_config_derive::CosmicConfigEntry;
use cosmic_config::{Config, CosmicConfigEntry};

pub const APP_ID: &str = "dev.cosmicext.PeekSwitcher";
pub const CONFIG_VERSION: u64 = 1;

#[derive(Clone, Debug, PartialEq, CosmicConfigEntry)]
pub struct PeekSwitcherConfig {
    pub icon_only_mode: bool,
    pub show_tile_label: bool,
    pub show_selected_title: bool,
    pub show_close_on_hover: bool,
    pub current_workspace_only: bool,
}

impl Default for PeekSwitcherConfig {
    fn default() -> Self {
        Self {
            icon_only_mode: false,
            show_tile_label: true,
            show_selected_title: true,
            show_close_on_hover: true,
            current_workspace_only: false,
        }
    }
}

impl PeekSwitcherConfig {
    pub fn load() -> (Option<Config>, Self) {
        let ctx = Config::new(APP_ID, CONFIG_VERSION).ok();
        let cfg = ctx
            .as_ref()
            .and_then(|c| Self::get_entry(c).ok())
            .unwrap_or_default();
        (ctx, cfg)
    }
}
