use serde::Serialize;

use crate::query::track::track_list_row::TrackListRow;

/// Un dossier marqué comme saga.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Saga {
    pub id: i64,
    pub library_id: i64,
    pub path: String,
    pub name: String,
    pub last_path: Option<String>,
    pub last_played_at: Option<String>,
}

/// Où l'on en est dans un morceau de la saga.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct SagaProgress {
    pub path: String,
    pub position: f64,
    pub finished: bool,
}

/// Une saga et son avancement, pour la liste.
#[derive(Debug, Clone, Serialize)]
pub struct SagaView {
    #[serde(flatten)]
    pub saga: Saga,
    pub track_count: usize,
    pub finished_count: usize,
    /// Secondes, tous morceaux confondus.
    pub total_duration: f64,
    /// Secondes écoutées : morceaux terminés et position des autres.
    pub listened_duration: f64,
    pub cover: Option<String>,
    /// Le morceau à reprendre : le dernier écouté, sinon le premier non terminé.
    pub current: Option<SagaCurrent>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SagaCurrent {
    pub path: String,
    pub title: String,
    pub index: usize,
    pub position: f64,
    pub duration: Option<f64>,
}

/// Les morceaux d'une saga, dans l'ordre, avec leur progression.
#[derive(Debug, Clone, Serialize)]
pub struct SagaDetail {
    pub saga: Saga,
    pub tracks: Vec<TrackListRow>,
    pub progress: Vec<SagaProgress>,
}
