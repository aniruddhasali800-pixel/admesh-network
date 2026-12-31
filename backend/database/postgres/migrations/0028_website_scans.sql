-- Additive migration for website scanning and publisher integration diagnostics.
-- Preserves all existing tables and rows from 0001..0027.

CREATE TABLE IF NOT EXISTS website_scans (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  organization_id uuid NOT NULL REFERENCES organizations(id),
  website_id uuid NOT NULL REFERENCES websites(id) ON DELETE CASCADE,
  target_url text NOT NULL,
  status text NOT NULL DEFAULT 'completed',
  http_status integer,
  content_type text,
  page_title text,
  meta_description text,
  language text,
  has_https boolean NOT NULL DEFAULT false,
  has_csp_header boolean NOT NULL DEFAULT false,
  detected_sdk boolean NOT NULL DEFAULT false,
  detected_placement_ids jsonb NOT NULL DEFAULT '[]'::jsonb,
  detected_categories jsonb NOT NULL DEFAULT '[]'::jsonb,
  findings jsonb NOT NULL DEFAULT '[]'::jsonb,
  error_message text,
  scanned_at timestamptz NOT NULL DEFAULT now(),
  created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS website_scans_website_idx
  ON website_scans(website_id, scanned_at DESC);

CREATE INDEX IF NOT EXISTS website_scans_org_idx
  ON website_scans(organization_id, scanned_at DESC);
