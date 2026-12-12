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

/// Colonnes de la base qui gardent un chemin absolu vers `data/` (pochettes, avatars, épisodes…).
const PATH_COLUMNS: &[(&str, &str)] = &[
    ("library", "cover"),
    ("library_albums", "cover_url"),
    ("library_artists", "custom_image_url"),
    ("library_cache", "thumbnail_path"),
    ("library_cache", "path"),
    ("playlists", "cover"),
    ("profil", "avatar"),
    ("queue_tracks", "cover"),
    ("queue_tracks", "path"),
    ("podcasts", "cover_path"),
    ("podcast_episodes", "local_path"),
    ("podcast_episodes", "file_path"),
    ("radio_stations", "logo_path"),
    ("radio_recent", "logo_path"),
    ("composer_images", "image_url"),
    ("search_recent", "cover"),
    ("offline_tracks", "path"),
    ("recent_files", "path"),
    ("track_liked", "path"),
];

/// Portable : si le dossier de l'application a bougé (zip, copie, autre lecteur), les chemins
/// absolus gardés en base vers `data/` sont réécrits vers le nouvel emplacement.
pub async fn rebase_stored_paths(pool: &sqlx::SqlitePool) {
    let marker = app_data_dir().join(".racine");
    let new_root = app_data_dir().to_string_lossy().into_owned();
    let mut old_root = std::fs::read_to_string(&marker).unwrap_or_default().trim().to_string();
    if old_root.is_empty() {
        // Première fois : les chemins viennent de l'ancien dossier (`%APPDATA%\…`), s'il a été repris.
        if let Some(legacy) = dirs::data_dir().map(|d| d.join(IDENTIFIER)).filter(|d| d.is_dir()) {
            old_root = legacy.to_string_lossy().into_owned();
        }
    }
    if old_root == new_root {
        return;
    }
    if !old_root.is_empty() && old_root != new_root {
        for (from, to) in [
            (old_root.clone(), new_root.clone()),
            (old_root.replace('\\', "/"), new_root.replace('\\', "/")),
        ] {
            for (table, column) in PATH_COLUMNS {
                let sql = format!(
                    "UPDATE {table} SET {column} = ?1 || substr({column}, length(?2) + 1) WHERE substr({column}, 1, length(?2)) = ?2"
                );
                if let Err(e) = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(&to).bind(&from).execute(pool).await {
                    log::debug!("Chemins {table}.{column} non réécrits : {e}");
                }
            }
        }
        log::info!("Dossier déplacé : chemins réécrits de {old_root} vers {new_root}");
    }
    let _ = std::fs::write(&marker, &new_root);
}
