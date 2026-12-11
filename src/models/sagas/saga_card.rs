/// Une saga, telle que la page l'affiche.
pub struct SagaCard {
    pub id: i64,
    pub name: String,
    pub path: String,
    pub cover: Option<String>,
    /// « 3/24 · Épisode 3 · 42:10 / 1:03:00 », « Terminée »…
    pub status: String,
    pub completed: bool,
    pub can_resume: bool,
    /// « Reprendre » ou « Commencer ».
    pub resume_label: String,
    /// Avancement au temps écouté, en pour cent.
    pub percent: f32,
    pub percent_label: String,
    /// « 4 / 24 morceaux écoutés · 3 h 10 min / 22 h 05 min ».
    pub stats: String,
    pub expanded: bool,
    /// Les morceaux, quand la saga est dépliée et lue.
    pub rows: Option<Vec<SagaRow>>,
}

/// Un morceau d'une saga dépliée.
pub struct SagaRow {
    pub number: String,
    pub title: String,
    pub path: String,
    pub finished: bool,
    pub playing: bool,
    /// Entamé : la part écoutée, en pour cent.
    pub progress: Option<f32>,
    /// « 12:40 / 1:03:20 » si entamé, sinon la durée.
    pub time: String,
}
