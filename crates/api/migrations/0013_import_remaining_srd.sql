CREATE TABLE conditions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    slug VARCHAR(100) NOT NULL UNIQUE,
    name VARCHAR(100) NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    data JSONB NOT NULL DEFAULT '{}',
    source_document VARCHAR(50),
    content_hash VARCHAR(64),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE feats (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    slug VARCHAR(100) NOT NULL UNIQUE,
    name VARCHAR(100) NOT NULL,
    feat_type VARCHAR(30) NOT NULL,
    prerequisite TEXT,
    data JSONB NOT NULL DEFAULT '{}',
    source_document VARCHAR(50),
    content_hash VARCHAR(64),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX feats_feat_type_idx ON feats(feat_type);

-- Rules glossary: one row per section, grouped by chapter.
CREATE TABLE rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    slug VARCHAR(150) NOT NULL UNIQUE,
    chapter_slug VARCHAR(100) NOT NULL,
    chapter VARCHAR(100) NOT NULL,
    position SMALLINT NOT NULL,
    name VARCHAR(150) NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    source_document VARCHAR(50),
    content_hash VARCHAR(64),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX rules_chapter_idx ON rules(chapter_slug, position);

-- Spell lists: which class can learn which spell.
CREATE TABLE class_spells (
    class_id UUID NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
    spell_id UUID NOT NULL REFERENCES spells(id) ON DELETE CASCADE,
    PRIMARY KEY (class_id, spell_id)
);

CREATE INDEX class_spells_spell_id_idx ON class_spells(spell_id);

ALTER TABLE spells
    ADD COLUMN concentration BOOLEAN NOT NULL DEFAULT false,
    ADD COLUMN ritual BOOLEAN NOT NULL DEFAULT false;

CREATE INDEX spells_school_idx ON spells(school);

ALTER TABLE items
    ADD COLUMN is_magic BOOLEAN NOT NULL DEFAULT false,
    ADD COLUMN requires_attunement BOOLEAN NOT NULL DEFAULT false;

CREATE INDEX items_is_magic_rarity_idx ON items(is_magic, rarity);

ALTER TABLE monsters
    ADD COLUMN armor_class INTEGER NOT NULL DEFAULT 10,
    ADD COLUMN hit_points INTEGER NOT NULL DEFAULT 1,
    ADD COLUMN hit_dice TEXT NOT NULL DEFAULT '',
    ADD COLUMN experience_points INTEGER NOT NULL DEFAULT 0;

CREATE INDEX monsters_monster_type_idx ON monsters(monster_type);
