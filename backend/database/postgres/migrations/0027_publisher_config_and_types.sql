-- Additive migration for Master Task publisher extensions.
-- Preserves all existing tables and rows from 0001..0026.

ALTER TABLE websites
  ADD COLUMN IF NOT EXISTS public_site_id text;

-- Backfill existing rows deterministically so the NOT NULL + UNIQUE constraint succeeds safely.
UPDATE websites
SET public_site_id = 'site_' || replace(id::text, '-', '')
WHERE public_site_id IS NULL OR public_site_id = '';

ALTER TABLE websites
  ALTER COLUMN public_site_id SET NOT NULL;

CREATE UNIQUE INDEX IF NOT EXISTS websites_public_site_id_idx
  ON websites(public_site_id);

ALTER TABLE placements
  ADD COLUMN IF NOT EXISTS placement_type text NOT NULL DEFAULT 'custom';

INSERT INTO ad_formats(code, description) VALUES
  ('image', 'Static image placement')
ON CONFLICT DO NOTHING;
