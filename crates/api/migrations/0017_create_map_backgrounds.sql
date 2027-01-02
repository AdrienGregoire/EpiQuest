-- Background image of a map, uploaded by the game master and kept by the server, so that players can be sent a version where the fogged cells are blacked out.
CREATE TABLE map_backgrounds (
    map_id UUID PRIMARY KEY REFERENCES maps(id) ON DELETE CASCADE,
    content_type VARCHAR(20) NOT NULL CHECK (content_type IN ('image/png', 'image/jpeg')),
    width INT NOT NULL CHECK (width > 0),
    height INT NOT NULL CHECK (height > 0),
    data BYTEA NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
