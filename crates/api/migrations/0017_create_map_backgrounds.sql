
Modifications qui ne seront pas validées :
  (utilisez "git add <fichier>..." pour mettre à jour ce qui sera validé)
  (utilisez "git restore <fichier>..." pour annuler les modifications dans le répertoire de travail)
        modifié :         Cargo.lock
        modifié :         Cargo.toml
        modifié :         crates/api/Cargo.toml
        modifié :         crates/api/src/lib.rs
        modifié :         crates/api/src/live.rs
        modifié :         crates/api/src/models/encounter.rs
        modifié :         crates/api/src/models/fog.rs
        modifié :         crates/api/src/models/mod.rs
        modifié :         crates/api/src/models/monster.rs
        modifié :         crates/api/src/models/note.rs
        modifié :         crates/api/src/models/pawn.rs
        modifié :         crates/api/src/models/rules_data.rs
        modifié :         crates/api/src/placement.rs
        modifié :         crates/api/src/projection.rs
        modifié :         crates/api/src/realtime/hub.rs
        modifié :         crates/api/src/realtime/message.rs
        modifié :         crates/api/src/routes/characters.rs
        modifié :         crates/api/src/routes/encounters.rs
        modifié :         crates/api/src/routes/fog.rs
        modifié :         crates/api/src/routes/layers.rs
        modifié :         crates/api/src/routes/maps.rs
        modifié :         crates/api/src/routes/mod.rs
        modifié :         crates/api/src/routes/monsters.rs
        modifié :         crates/api/src/routes/notes.rs
        modifié :         crates/api/src/routes/pawns.rs
        modifié :         crates/api/src/routes/ws.rs
        modifié :         crates/api/tests/encounters.rs
        modifié :         crates/api/tests/live_sync.rs
        modifié :         crates/api/tests/monsters.rs
        modifié :         crates/api/tests/player_view.rs
        modifié :         crates/rules/src/encounter.rs
        modifié :         crates/shared/src/lib.rs
        modifié :         docs/developer/api.md
        modifié :         docs/developer/maps.md
        modifié :         docs/project/realtime.md
        modifié :         docs/project/user/faq.md
        modifié :         docs/project/user/gm-guide.md
        modifié :         docs/project/user/player-guide.md

Fichiers non suivis:
  (utilisez "git add <fichier>..." pour inclure dans ce qui sera validé)
        .venv/
        crates/api/migrations/0017_create_map_backgrounds.sql
        crates/api/src/background.rs
        crates/api/src/models/background.rs
        crates/api/src/routes/background.rs
        crates/api/tests/map_background.rs

aucune modification n'a été ajoutée à la validation (utilisez "git add" ou "git commit -a")
➜  EpiQuest git:(feat/player-view-background) ✗ -- Background image of a map, uploaded by the game master and kept by the server,
-- so that players can be sent a version where the fogged cells are blacked out.
CREATE TABLE map_backgrounds (
    map_id UUID PRIMARY KEY REFERENCES maps(id) ON DELETE CASCADE,
    content_type VARCHAR(20) NOT NULL CHECK (content_type IN ('image/png', 'image/jpeg')),
    width INT NOT NULL CHECK (width > 0),
    height INT NOT NULL CHECK (height > 0),
    data BYTEA NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
