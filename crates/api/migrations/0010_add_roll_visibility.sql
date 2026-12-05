ALTER TABLE rolls
    ADD COLUMN visibility VARCHAR(10) NOT NULL DEFAULT 'public'
        CHECK (visibility IN ('public', 'private', 'hidden'));

-- is_private was documented as "GM-only roll", which is what 'hidden' now means.
UPDATE rolls SET visibility = 'hidden' WHERE is_private;

ALTER TABLE rolls DROP COLUMN is_private;

-- Session history: newest first, keyset pagination on (created_at, id).
CREATE INDEX rolls_campaign_history_idx ON rolls(campaign_id, created_at DESC, id DESC);