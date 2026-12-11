use crate::entity::library::saga::{SagaDetail, SagaView};

/// État de la page Sagas.
#[derive(Default)]
pub struct SagasPage {
    pub library_id: i64,
    pub loading: bool,
    pub sagas: Vec<SagaView>,
    /// La saga dépliée et ses morceaux, une fois lus.
    pub open: Option<i64>,
    pub detail: Option<SagaDetail>,
}
