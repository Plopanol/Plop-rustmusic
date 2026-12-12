//! Une seule instance par dossier de données : un verrou exclusif sur `data/instance.lock`,
//! gardé tant que le processus vit. Le système le libère à la sortie, même après un plantage.
//! Deux copies portables aux dossiers `data/` distincts restent lançables côte à côte.

use std::fs::{File, OpenOptions, TryLockError};
use std::sync::OnceLock;

static LOCK: OnceLock<File> = OnceLock::new();

/// Prend le verrou. `false` : une autre instance utilise déjà ces données.
/// Si le fichier de verrou est inutilisable, on laisse démarrer plutôt que de bloquer l'application.
pub fn acquire() -> bool {
    let dir = crate::app::platform::paths::app_data_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return true;
    }
    let file = match OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join("instance.lock"))
    {
        Ok(file) => file,
        Err(error) => {
            log::warn!("verrou d'instance : ouverture impossible ({error})");
            return true;
        }
    };
    match file.try_lock() {
        Ok(()) => {
            let _ = LOCK.set(file);
            true
        }
        Err(TryLockError::WouldBlock) => false,
        Err(TryLockError::Error(error)) => {
            log::warn!("verrou d'instance : indisponible ({error})");
            true
        }
    }
}
