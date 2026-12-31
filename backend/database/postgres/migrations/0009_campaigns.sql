CREATE INDEX campaigns_org_status_idx ON campaigns(organization_id,status); CREATE INDEX campaigns_schedule_idx ON campaigns(starts_at,ends_at);
