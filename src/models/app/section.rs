/// Une section de la bibliothèque.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Section {
    Tracks,
    Artists,
    Albums,
    Genres,
    Years,
    Quality,
    Folders,
    /// Livres audio et feuilletons : dossiers marqués, repris là où on s'est arrêté.
    Sagas,
    Mixes,
}
