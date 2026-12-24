use cosmic::desktop::fde;
use std::path::PathBuf;

pub async fn icon_for_app_id(app_id: String) -> Option<PathBuf> {
    tokio::task::spawn_blocking(move || find_icon(&app_id))
        .await
        .ok()
        .flatten()
}

fn default_app_icon() -> Option<PathBuf> {
    freedesktop_icons::lookup("application-default")
        .with_theme("Cosmic")
        .force_svg()
        .with_cache()
        .find()
        .or_else(|| {
            freedesktop_icons::lookup("application-x-executable")
                .with_theme("default")
                .with_size(128)
                .with_cache()
                .find()
        })
}

fn find_icon(app_id: &str) -> Option<PathBuf> {
    for path in fde::Iter::new(fde::default_paths()) {
        let Ok(de) = fde::DesktopEntry::from_path::<String>(path, None) else {
            continue;
        };
        if de.appid == app_id || de.startup_wm_class() == Some(app_id) {
            return freedesktop_icons::lookup(de.icon().unwrap_or(&de.appid))
                .with_size(128)
                .with_cache()
                .find()
                .or_else(default_app_icon);
        }
    }
    default_app_icon()
}
