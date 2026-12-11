//! Sagas : dossiers écoutés au long cours (livres audio, feuilletons), avec leur progression.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::path::Path;

use crate::app::State;

use crate::app::platform::app_state::AppState;
use crate::entity::library::saga::{Saga, SagaCurrent, SagaDetail, SagaProgress, SagaView};
use crate::helper::error::app_error::{AppError, ErrorCode};
use crate::query::track::track_list_row::TrackListRow;
use crate::repository::library::library_track_repository::LibraryTrackRepository;
use crate::repository::library::saga_repository::SagaRepository;

/// Sous cette distance de la fin, un morceau compte comme écouté.
const FIN_MORCEAU: f64 = 30.0;

/// « Épisode 2 » avant « Épisode 10 » : les chiffres se comparent comme des nombres.
fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let mut na = String::new();
                while let Some(c) = a.peek().copied().filter(char::is_ascii_digit) {
                    na.push(c);
                    a.next();
                }
                let mut nb = String::new();
                while let Some(c) = b.peek().copied().filter(char::is_ascii_digit) {
                    nb.push(c);
                    b.next();
                }
                let (ta, tb) = (na.trim_start_matches('0'), nb.trim_start_matches('0'));
                let o = ta.len().cmp(&tb.len()).then_with(|| ta.cmp(tb));
                if o != Ordering::Equal {
                    return o;
                }
            }
            (Some(x), Some(y)) => {
                let o = x.to_lowercase().cmp(y.to_lowercase());
                if o != Ordering::Equal {
                    return o;
                }
                a.next();
                b.next();
            }
        }
    }
}

/// Les morceaux de la saga, dans l'ordre d'écoute.
async fn saga_tracks(state: &AppState, saga: &Saga) -> Result<Vec<TrackListRow>, AppError> {
    let mut tracks =
        LibraryTrackRepository::find_tracks_under_path(&state.pool, saga.library_id, &saga.path)
            .await
            .map_err(AppError::from)?;
    tracks.sort_by(|a, b| {
        natural_cmp(&a.path, &b.path)
            .then(a.disc_number.cmp(&b.disc_number))
            .then(a.track_number.cmp(&b.track_number))
    });
    Ok(tracks)
}

/// Avancement d'une saga, d'après ses morceaux et leur progression.
fn summarize(saga: Saga, tracks: &[TrackListRow], progress: &[SagaProgress]) -> SagaView {
    let par_chemin: HashMap<&str, &SagaProgress> =
        progress.iter().map(|p| (p.path.as_str(), p)).collect();
    let duree = |t: &TrackListRow| t.duration.unwrap_or(0.0).max(0.0);

    let mut finished_count = 0;
    let mut listened_duration = 0.0;
    for t in tracks {
        match par_chemin.get(t.path.as_str()) {
            Some(p) if p.finished => {
                finished_count += 1;
                listened_duration += duree(t);
            }
            Some(p) => listened_duration += p.position.min(duree(t)),
            None => {}
        }
    }

    // Le dernier écouté s'il n'est pas fini ; sinon le premier non terminé qui le suit.
    let dernier = saga
        .last_path
        .as_deref()
        .and_then(|l| tracks.iter().position(|t| t.path == l));
    let fini = |t: &TrackListRow| par_chemin.get(t.path.as_str()).is_some_and(|p| p.finished);
    let index = match dernier {
        Some(i) if !fini(&tracks[i]) => Some(i),
        Some(i) => tracks
            .iter()
            .enumerate()
            .skip(i + 1)
            .find(|(_, t)| !fini(t))
            .map(|(i, _)| i),
        None => tracks.iter().position(|t| !fini(t)),
    };
    let current = index.map(|i| {
        let t = &tracks[i];
        SagaCurrent {
            path: t.path.clone(),
            title: t.title.clone(),
            index: i,
            position: par_chemin
                .get(t.path.as_str())
                .filter(|p| !p.finished)
                .map_or(0.0, |p| p.position),
            duration: t.duration,
        }
    });

    SagaView {
        track_count: tracks.len(),
        finished_count,
        total_duration: tracks.iter().map(duree).sum(),
        listened_duration,
        cover: tracks.iter().find_map(|t| t.thumbnail_path.clone()),
        current,
        saga,
    }
}

pub async fn get_sagas(
    state: State<'_, AppState>,
    library_id: i64,
) -> Result<Vec<SagaView>, AppError> {
    let sagas = SagaRepository::find_by_library_id(&state.pool, library_id)
        .await
        .map_err(AppError::from)?;
    let mut vues = Vec::with_capacity(sagas.len());
    for saga in sagas {
        let tracks = saga_tracks(&state, &saga).await?;
        let progress = SagaRepository::progress(&state.pool, saga.id)
            .await
            .map_err(AppError::from)?;
        vues.push(summarize(saga, &tracks, &progress));
    }
    Ok(vues)
}

pub async fn get_saga(state: State<'_, AppState>, saga_id: i64) -> Result<SagaDetail, AppError> {
    let saga = SagaRepository::find_by_id(&state.pool, saga_id)
        .await
        .map_err(AppError::from)?
        .ok_or(AppError::from(ErrorCode::NotInLibrary))?;
    let tracks = saga_tracks(&state, &saga).await?;
    let progress = SagaRepository::progress(&state.pool, saga_id)
        .await
        .map_err(AppError::from)?;
    Ok(SagaDetail {
        saga,
        tracks,
        progress,
    })
}

/// Les dossiers marqués de la bibliothèque, sans leur avancement (vue Dossiers).
pub async fn get_saga_folders(
    state: State<'_, AppState>,
    library_id: i64,
) -> Result<Vec<Saga>, AppError> {
    SagaRepository::find_by_library_id(&state.pool, library_id)
        .await
        .map_err(AppError::from)
}

pub async fn add_saga(
    state: State<'_, AppState>,
    library_id: i64,
    path: String,
) -> Result<i64, AppError> {
    let name = Path::new(path.trim_end_matches(['/', '\\']))
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.clone());
    SagaRepository::insert(&state.pool, library_id, &path, &name)
        .await
        .map_err(AppError::from)
}

pub async fn remove_saga(state: State<'_, AppState>, saga_id: i64) -> Result<(), AppError> {
    SagaRepository::delete(&state.pool, saga_id)
        .await
        .map_err(AppError::from)
}

pub async fn reset_saga(state: State<'_, AppState>, saga_id: i64) -> Result<(), AppError> {
    SagaRepository::reset(&state.pool, saga_id)
        .await
        .map_err(AppError::from)
}

pub async fn set_saga_track_finished(
    state: State<'_, AppState>,
    saga_id: i64,
    path: String,
    finished: bool,
) -> Result<(), AppError> {
    SagaRepository::set_finished(&state.pool, saga_id, &path, finished)
        .await
        .map_err(AppError::from)
}

/// Où reprendre ce fichier s'il fait partie d'une saga (`None` : hors saga).
pub async fn saga_resume_position(
    state: State<'_, AppState>,
    path: String,
) -> Result<Option<f64>, AppError> {
    let Some(saga) = SagaRepository::find_for_path(&state.pool, &path)
        .await
        .map_err(AppError::from)?
    else {
        return Ok(None);
    };
    let p = SagaRepository::progress_of(&state.pool, saga.id, &path)
        .await
        .map_err(AppError::from)?;
    Ok(Some(p.filter(|p| !p.finished).map_or(0.0, |p| p.position)))
}

/// Retient la position si le fichier est dans une saga. Rend `true` s'il l'est.
pub async fn save_position(
    pool: &sqlx::SqlitePool,
    path: &str,
    position: f64,
    duration: Option<f64>,
) -> bool {
    let Ok(Some(saga)) = SagaRepository::find_for_path(pool, path).await else {
        return false;
    };
    let finished = duration.is_some_and(|d| d > FIN_MORCEAU * 2.0 && position >= d - FIN_MORCEAU);
    let _ = SagaRepository::save_position(pool, saga.id, path, position, finished).await;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piste(path: &str, duration: f64) -> TrackListRow {
        TrackListRow {
            path: path.into(),
            title: path.into(),
            duration: Some(duration),
            disc_number: 1,
            ..Default::default()
        }
    }

    fn saga(last: Option<&str>) -> Saga {
        Saga {
            id: 1,
            library_id: 1,
            path: "/s".into(),
            name: "S".into(),
            last_path: last.map(Into::into),
            last_played_at: None,
        }
    }

    fn prog(path: &str, position: f64, finished: bool) -> SagaProgress {
        SagaProgress {
            path: path.into(),
            position,
            finished,
        }
    }

    #[test]
    fn episodes_sort_by_number_not_by_text() {
        let mut v = vec!["/s/Episode 10.mp3", "/s/Episode 2.mp3", "/s/episode 1.mp3"];
        v.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(
            v,
            ["/s/episode 1.mp3", "/s/Episode 2.mp3", "/s/Episode 10.mp3"]
        );
    }

    #[test]
    fn resume_points_at_the_last_unfinished_track() {
        let tracks = [
            piste("/s/1", 3600.0),
            piste("/s/2", 3600.0),
            piste("/s/3", 3600.0),
        ];
        let v = summarize(
            saga(Some("/s/2")),
            &tracks,
            &[prog("/s/1", 0.0, true), prog("/s/2", 1200.0, false)],
        );
        let c = v.current.unwrap();
        assert_eq!((c.index, c.position), (1, 1200.0));
        assert_eq!(v.finished_count, 1);
        assert_eq!(v.listened_duration, 4800.0);
    }

    #[test]
    fn a_finished_last_track_moves_on_to_the_next() {
        let tracks = [piste("/s/1", 3600.0), piste("/s/2", 3600.0)];
        let v = summarize(saga(Some("/s/1")), &tracks, &[prog("/s/1", 3590.0, true)]);
        let c = v.current.unwrap();
        assert_eq!((c.index, c.position), (1, 0.0));
    }

    #[test]
    fn a_completed_saga_has_nothing_to_resume() {
        let tracks = [piste("/s/1", 3600.0)];
        let v = summarize(saga(Some("/s/1")), &tracks, &[prog("/s/1", 0.0, true)]);
        assert!(v.current.is_none());
        assert_eq!(v.finished_count, 1);
    }
}
