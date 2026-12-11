-- Sagas : dossiers marqués pour une écoute au long cours (livres audio, feuilletons).
-- Un dossier, sous-dossiers compris, forme une saga ; ses fichiers ne sont jamais modifiés.

CREATE TABLE sagas (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  library_id INTEGER NOT NULL,
  path TEXT NOT NULL,
  name TEXT NOT NULL,
  -- Le dernier morceau écouté : celui que « Reprendre » relance.
  last_path TEXT NULL,
  last_played_at DATETIME NULL,
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  FOREIGN KEY (library_id) REFERENCES library(id) ON DELETE CASCADE,
  UNIQUE (library_id, path)
);

-- Progression par morceau, propre à la saga : les récents s'effacent, elle non.
CREATE TABLE saga_progress (
  saga_id INTEGER NOT NULL,
  path TEXT NOT NULL,
  -- Secondes écoutées.
  position REAL NOT NULL DEFAULT 0,
  finished INTEGER NOT NULL DEFAULT 0,
  updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (saga_id, path),
  FOREIGN KEY (saga_id) REFERENCES sagas(id) ON DELETE CASCADE
);
