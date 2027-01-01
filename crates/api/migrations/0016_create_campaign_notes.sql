-- Private game master records of a campaign: free notes, NPCs, places and quests.
CREATE TABLE campaign_notes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    campaign_id UUID NOT NULL REFERENCES campaigns(id) ON DELETE CASCADE,
    kind VARCHAR(10) NOT NULL CHECK (kind IN ('note', 'npc', 'place', 'quest')),
    title VARCHAR(150) NOT NULL,
    body TEXT NOT NULL DEFAULT '',
    tags TEXT[] NOT NULL DEFAULT '{}',
    data JSONB NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX campaign_notes_campaign_kind_idx ON campaign_notes(campaign_id, kind);
CREATE INDEX campaign_notes_tags_idx ON campaign_notes USING GIN (tags);

-- A record pointing to another one of the same campaign, such as an NPC living in a place.
CREATE TABLE campaign_note_links (
    note_id UUID NOT NULL REFERENCES campaign_notes(id) ON DELETE CASCADE,
    linked_id UUID NOT NULL REFERENCES campaign_notes(id) ON DELETE CASCADE,
    PRIMARY KEY (note_id, linked_id),
    CHECK (note_id <> linked_id)
);

CREATE INDEX campaign_note_links_linked_id_idx ON campaign_note_links(linked_id);
