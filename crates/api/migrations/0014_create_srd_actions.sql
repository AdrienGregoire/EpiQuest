CREATE TABLE srd_actions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    slug VARCHAR(200) NOT NULL UNIQUE,
    source_kind VARCHAR(20) NOT NULL,
    source_slug VARCHAR(150) NOT NULL,
    name VARCHAR(150) NOT NULL,
    coverage VARCHAR(10) NOT NULL CHECK (coverage IN ('full', 'partial', 'manual', 'curated')),
    action JSONB,
    notes JSONB NOT NULL DEFAULT '[]',
    source_document VARCHAR(50),
    content_hash VARCHAR(64),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK ((action IS NULL) = (coverage = 'manual'))
);

CREATE INDEX srd_actions_source_idx ON srd_actions(source_kind, source_slug);
