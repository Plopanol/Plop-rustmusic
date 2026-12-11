use crate::models::sagas::SagaCard;

/// Ce qu'affiche la page Sagas.
pub struct SagasView {
    pub loading: bool,
    pub cards: Vec<SagaCard>,
}
