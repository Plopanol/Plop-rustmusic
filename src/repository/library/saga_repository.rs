use crate::entity::library::saga::{Saga, SagaProgress};

pub struct SagaRepository;

const COLONNES: &str =
    "id, library_id, path, name, last_path, CAST(last_played_at AS TEXT) AS last_played_at";

/// `chemin` est-il dans le dossier `dossier` (sous-dossiers compris) ?
///
/// Préfixe suivi d'un séparateur, comme `find_tracks_under_path` : « Tome 1 »
/// n'attrape pas « Tome 10 ».
pub fn contains_path(dossier: &str, chemin: &str) -> bool {
    let base = dossier.trim_end_matches(['/', '\\']);
    chemin
        .strip_prefix(base)
        .is_some_and(|reste| reste.starts_with(['/', '\\']))
}

impl SagaRepository {
    pub async fn find_by_library_id<'e, E>(
        exec: E,
        library_id: i64,
    ) -> Result<Vec<Saga>, sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        let sql = format!("SELECT {COLONNES} FROM sagas WHERE library_id = ? ORDER BY last_played_at IS NULL, last_played_at DESC, name COLLATE NOCASE");
        sqlx::query_as::<_, Saga>(sqlx::AssertSqlSafe(sql))
            .bind(library_id)
            .fetch_all(exec)
            .await
    }

    pub async fn find_by_id<'e, E>(exec: E, saga_id: i64) -> Result<Option<Saga>, sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        let sql = format!("SELECT {COLONNES} FROM sagas WHERE id = ?");
        sqlx::query_as::<_, Saga>(sqlx::AssertSqlSafe(sql))
            .bind(saga_id)
            .fetch_optional(exec)
            .await
    }

    /// Toutes les sagas, toutes bibliothèques : un même fichier peut relever de plusieurs.
    pub async fn find_all<'e, E>(exec: E) -> Result<Vec<Saga>, sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        let sql = format!("SELECT {COLONNES} FROM sagas");
        sqlx::query_as::<_, Saga>(sqlx::AssertSqlSafe(sql))
            .fetch_all(exec)
            .await
    }

    /// La saga qui contient ce fichier ; la plus profonde si deux s'emboîtent.
    pub async fn find_for_path<'e, E>(exec: E, path: &str) -> Result<Option<Saga>, sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        let sagas = Self::find_all(exec).await?;
        Ok(sagas
            .into_iter()
            .filter(|s| contains_path(&s.path, path))
            .max_by_key(|s| s.path.len()))
    }

    pub async fn insert<'e, E>(
        exec: E,
        library_id: i64,
        path: &str,
        name: &str,
    ) -> Result<i64, sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        sqlx::query_scalar::<_, i64>(
            "INSERT INTO sagas (library_id, path, name) VALUES (?, ?, ?)
             ON CONFLICT (library_id, path) DO UPDATE SET name = excluded.name
             RETURNING id",
        )
        .bind(library_id)
        .bind(path.trim_end_matches(['/', '\\']))
        .bind(name)
        .fetch_one(exec)
        .await
    }

    pub async fn delete(pool: &sqlx::SqlitePool, saga_id: i64) -> Result<(), sqlx::Error> {
        let mut tx = pool.begin().await?;
        sqlx::query("DELETE FROM saga_progress WHERE saga_id = ?")
            .bind(saga_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM sagas WHERE id = ?")
            .bind(saga_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await
    }

    pub async fn progress<'e, E>(exec: E, saga_id: i64) -> Result<Vec<SagaProgress>, sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        sqlx::query_as::<_, SagaProgress>(
            "SELECT path, position, finished FROM saga_progress WHERE saga_id = ?",
        )
        .bind(saga_id)
        .fetch_all(exec)
        .await
    }

    pub async fn progress_of<'e, E>(
        exec: E,
        saga_id: i64,
        path: &str,
    ) -> Result<Option<SagaProgress>, sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        sqlx::query_as::<_, SagaProgress>(
            "SELECT path, position, finished FROM saga_progress WHERE saga_id = ? AND path = ?",
        )
        .bind(saga_id)
        .bind(path)
        .fetch_optional(exec)
        .await
    }

    /// Retient la position et fait de ce morceau celui à reprendre.
    ///
    /// `finished` ne repasse jamais à faux ici : réécouter un passage d'un
    /// morceau fini ne le rend pas « en cours ».
    pub async fn save_position(
        pool: &sqlx::SqlitePool,
        saga_id: i64,
        path: &str,
        position: f64,
        finished: bool,
    ) -> Result<(), sqlx::Error> {
        let mut tx = pool.begin().await?;
        sqlx::query(
            "INSERT INTO saga_progress (saga_id, path, position, finished, updated_at)
             VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP)
             ON CONFLICT (saga_id, path) DO UPDATE SET
                position = excluded.position,
                finished = MAX(saga_progress.finished, excluded.finished),
                updated_at = excluded.updated_at",
        )
        .bind(saga_id)
        .bind(path)
        .bind(position)
        .bind(finished)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "UPDATE sagas SET last_path = ?, last_played_at = CURRENT_TIMESTAMP WHERE id = ?",
        )
        .bind(path)
        .bind(saga_id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await
    }

    /// Coché ou décoché à la main : un morceau marqué repart du début.
    pub async fn set_finished<'e, E>(
        exec: E,
        saga_id: i64,
        path: &str,
        finished: bool,
    ) -> Result<(), sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        sqlx::query(
            "INSERT INTO saga_progress (saga_id, path, position, finished, updated_at)
             VALUES (?, ?, 0, ?, CURRENT_TIMESTAMP)
             ON CONFLICT (saga_id, path) DO UPDATE SET
                position = 0, finished = excluded.finished, updated_at = excluded.updated_at",
        )
        .bind(saga_id)
        .bind(path)
        .bind(finished)
        .execute(exec)
        .await?;
        Ok(())
    }

    /// Tout recommencer.
    pub async fn reset(pool: &sqlx::SqlitePool, saga_id: i64) -> Result<(), sqlx::Error> {
        let mut tx = pool.begin().await?;
        sqlx::query("DELETE FROM saga_progress WHERE saga_id = ?")
            .bind(saga_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE sagas SET last_path = NULL, last_played_at = NULL WHERE id = ?")
            .bind(saga_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn pool() -> sqlx::SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!("./SQL/").run(&pool).await.unwrap();
        sqlx::query("INSERT OR IGNORE INTO profil (id, name) VALUES (1, 'T')")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT OR IGNORE INTO library (id, profil_id, name) VALUES (1, 1, 'L')")
            .execute(&pool)
            .await
            .unwrap();
        pool
    }

    #[test]
    fn folder_prefix_needs_a_separator() {
        assert!(contains_path(
            "S:\\Livres\\Tome 1",
            "S:\\Livres\\Tome 1\\01.mp3"
        ));
        assert!(contains_path("/m/Saga/", "/m/Saga/Saison 2/03.mp3"));
        assert!(!contains_path(
            "S:\\Livres\\Tome 1",
            "S:\\Livres\\Tome 10\\01.mp3"
        ));
        assert!(!contains_path("/m/Saga", "/m/Saga"));
    }

    #[tokio::test]
    async fn the_deepest_saga_owns_the_file() {
        let pool = pool().await;
        SagaRepository::insert(&pool, 1, "/m/Sagas", "Sagas")
            .await
            .unwrap();
        let tome = SagaRepository::insert(&pool, 1, "/m/Sagas/Tome 1/", "Tome 1")
            .await
            .unwrap();

        let saga = SagaRepository::find_for_path(&pool, "/m/Sagas/Tome 1/01.mp3")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(saga.id, tome);
        assert!(SagaRepository::find_for_path(&pool, "/m/Autre/01.mp3")
            .await
            .unwrap()
            .is_none());
    }

    #[tokio::test]
    async fn listening_again_keeps_a_track_finished() {
        let pool = pool().await;
        let id = SagaRepository::insert(&pool, 1, "/m/Saga", "Saga")
            .await
            .unwrap();

        SagaRepository::save_position(&pool, id, "/m/Saga/01.mp3", 3590.0, true)
            .await
            .unwrap();
        SagaRepository::save_position(&pool, id, "/m/Saga/01.mp3", 120.0, false)
            .await
            .unwrap();

        let p = SagaRepository::progress_of(&pool, id, "/m/Saga/01.mp3")
            .await
            .unwrap()
            .unwrap();
        assert!(p.finished);
        assert_eq!(p.position, 120.0);
        let saga = SagaRepository::find_by_id(&pool, id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(saga.last_path.as_deref(), Some("/m/Saga/01.mp3"));
    }

    #[tokio::test]
    async fn reset_forgets_progress_and_current_track() {
        let pool = pool().await;
        let id = SagaRepository::insert(&pool, 1, "/m/Saga", "Saga")
            .await
            .unwrap();
        SagaRepository::save_position(&pool, id, "/m/Saga/01.mp3", 42.0, false)
            .await
            .unwrap();
        SagaRepository::set_finished(&pool, id, "/m/Saga/02.mp3", true)
            .await
            .unwrap();

        SagaRepository::reset(&pool, id).await.unwrap();

        assert!(SagaRepository::progress(&pool, id)
            .await
            .unwrap()
            .is_empty());
        assert!(SagaRepository::find_by_id(&pool, id)
            .await
            .unwrap()
            .unwrap()
            .last_path
            .is_none());
    }
}
