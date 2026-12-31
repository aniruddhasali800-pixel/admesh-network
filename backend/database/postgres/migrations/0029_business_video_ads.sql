-- Additive migration for Business/Advertiser video ads.
-- Preserves all existing tables and rows from 0001..0028.

CREATE TABLE IF NOT EXISTS business_ads (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  organization_id uuid NOT NULL REFERENCES organizations(id),
  title text NOT NULL,
  description text NOT NULL DEFAULT '',
  destination_url text NOT NULL,
  format text NOT NULL DEFAULT 'video',
  status text NOT NULL DEFAULT 'draft',
  video_storage_key text,
  video_content_type text,
  video_original_name text,
  video_size_bytes bigint,
  video_sha256 bytea,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS business_ads_org_created_idx
  ON business_ads(organization_id, created_at DESC);

CREATE INDEX IF NOT EXISTS business_ads_status_created_idx
  ON business_ads(status, created_at DESC);
