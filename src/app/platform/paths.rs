//! Dossiers de l'application. L'application est portable : toutes les données (base,
//! pochettes, journaux, réglages, état de la fenêtre) vivent dans `data/`, à côté de
//! l'exécutable. `RUSTMUSIC_DATA_DIR` remplace ce dossier : un clone de travail teste sur
//! une copie sans toucher aux vraies données.

use std::path::{Path, PathBuf};

/// Ancien identifiant, nom de l'ancien dossier de données (`%APPDATA%\com.larevuegeek.rustmusic`).
pub const IDENTIFIER: &str = "com.larevuegeek.rustmusic";

/// Le dossier des données : `RUSTMUSIC_DATA_DIR` s'il est posé, sinon `data/` à côté de l'exécutable.
pub fn data_root() -> Option<PathBuf> {
    match std::env::var_os("RUSTMUSIC_DATA_DIR") {
        Some(dir) if !dir.is_empty() => Some(PathBuf::from(dir)),
        _ => std::env::current_exe().ok()?.parent().map(|p| p.join("data")),
    }
}

/// Données de l'application (base, pochettes, journaux).
pub fn app_data_dir() -> PathBuf {
    data_root().unwrap_or_else(|| PathBuf::from("data"))
}

/// Configuration de l'application (état de la fenêtre) : le même dossier, rien ailleurs.
pub fn app_config_dir() -> PathBuf {
    app_data_dir()
}

/// Le cache des pochettes.
pub fn covers_dir() -> PathBuf {
    app_data_dir().join("covers")
}

/// Reprend une fois les données de l'ancien emplacement (`%APPDATA%\com.larevuegeek.rustmusic`,
/// `~/.local/share/…`) dans `data/`, si `data/` n'existe pas encore. L'ancien dossier reste en place.
pub fn migrate_legacy_data() {
    let target = app_data_dir();
    if target.exists() || std::env::var_os("RUSTMUSIC_DATA_DIR").is_some_and(|d| !d.is_empty()) {
        return;
    }
    let Some(legacy) = dirs::data_dir().map(|d| d.join(IDENTIFIER)).filter(|d| d.is_dir()) else {
        return;
    };
    match copy_dir(&legacy, &target) {
        Ok(()) => log::info!("Données reprises de {} vers {}", legacy.display(), target.display()),
        Err(e) => log::error!("Reprise des données de {} impossible : {e}", legacy.display()),
    }
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &dest)?;
        } else {
            std::fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}
