#[derive(Debug, Clone, PartialEq)]
pub enum SagasMsg {
    /// Relance la saga au morceau à reprendre.
    Resume(i64),
    /// Déplie ou replie la liste des morceaux d'une saga.
    Expand(i64),
    /// Lit la saga à partir de ce morceau.
    Play(i64, String),
    /// Coche (ou décoche) un morceau comme écouté.
    Finished(i64, String, bool),
    /// Demande, puis efface, toute la progression.
    Reset(i64),
    ResetConfirmed(i64),
    /// Demande, puis retire la saga (les fichiers restent).
    Remove(i64),
    RemoveConfirmed(i64),
}
