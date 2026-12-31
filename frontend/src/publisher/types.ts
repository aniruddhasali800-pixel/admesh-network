export type WebsiteCategory =
  | "Technology & Software"
  | "News & Media"
  | "Finance & Business"
  | "Gaming & Esports"
  | "Education"
  | "E-Commerce & Lifestyle"
  | "Developer Tools"
  | (string & {});

export type VerificationStatus = "unverified" | "pending" | "verified" | "failed" | "expired";
export type VerificationMethod = "dns_txt" | "html_file" | "http_file" | "html_meta";
export type IntegrationStatus =
  | "not_configured"
  | "pending_domain_verification"
  | "ready_for_sdk_integration"
  | "configured_preview"
  | "needs_backend";

export interface PublisherSettingsDto {
  default_currency?: string | null;
  auto_verify_retry: boolean;
  email_notifications: boolean;
  webhook_url?: string | null;
}

export interface PublisherProfileDto {
  id: string;
  organization_id: string;
  display_name: string;
  contact_email: string | null;
  country: string;
  status: "pending_review" | "active" | "suspended";
  settings: PublisherSettingsDto;
  created_at: string;
  updated_at: string;
}

export interface PublisherWebsite {
  id: string;
  publisherId: string;
  name: string;
  domain: string;
  canonicalUrl?: string;
  category: WebsiteCategory;
  description: string;
  country: string;
  language: string;
  verificationStatus: VerificationStatus;
  verificationMethod: VerificationMethod;
  verificationToken: string;
  verificationLastCheckedAt?: string;
  verificationMessage?: string;
  integrationStatus: IntegrationStatus;
  configVersion: number;
  createdAt: string;
  updatedAt: string;
}

export interface VerificationInstructionsDto {
  method: "dns_txt" | "http_file";
  dns_record_type?: string | null;
  dns_host?: string | null;
  dns_value?: string | null;
  http_file_url?: string | null;
  http_file_content?: string | null;
}

export interface VerificationChallengeViewDto {
  id: string;
  website_id: string;
  hostname: string;
  method: "dns_txt" | "http_file";
  status: "pending" | "verified" | "failed" | "expired";
  expires_at: string | null;
  verified_at: string | null;
  last_checked_at: string | null;
  last_error: string | null;
}

export interface VerificationHistoryEntryDto {
  id: string;
  domain_id: string;
  website_id: string;
  method: "dns_txt" | "http_file";
  outcome: string;
  detail: string | null;
  checked_at: string;
}

export interface VerificationStatusSnapshotDto {
  website_id: string;
  domain: string;
  website_status: string;
  challenge: VerificationChallengeViewDto | null;
  history: VerificationHistoryEntryDto[];
}

export interface WebsiteConfigDto {
  publisher_id: string;
  website_id: string;
  domain: string;
  integration_status: string;
  ad_delivery_enabled: boolean;
  enabled_features: string[];
  placements: Array<{
    id: string;
    name: string;
    format: AdFormat;
    width: number | null;
    height: number | null;
    responsive: boolean;
    status: string;
  }>;
  supported_formats: string[];
  config_version: number;
}

export type AdFormat = "banner" | "native" | "video" | "in_feed" | "responsive";
export type PlacementStatus = "enabled" | "disabled" | "pending_review";

export interface AdPlacement {
  id: string;
  websiteId: string;
  name: string;
  format: AdFormat;
  width: number | "auto";
  height: number | "auto";
  responsive: boolean;
  status: PlacementStatus;
  createdAt: string;
}

export type ApiKeyPermission =
  | "websites:read"
  | "placements:read"
  | "placements:write"
  | "analytics:read"
  | "delivery:serve"
  | "payouts:read";

export type ApiKeyStatus = "preview_only" | "rotated_preview" | "revoked";

export interface PublisherApiKey {
  id: string;
  name: string;
  maskedPreview: string;
  permissions: ApiKeyPermission[];
  expiresAt: string | null;
  status: ApiKeyStatus;
  lastUsedAt: string | null;
  createdAt: string;
}

export interface PayoutProfile {
  accountHolder: string;
  payoutMethod: "bank_transfer" | "wire" | "ach";
  bankName: string;
  routingLast4: string;
  accountLast4: string;
  currency: string;
  taxFormType: "W-9" | "W-8BEN" | "W-8BEN-E" | "not_submitted";
  taxIdLast4: string;
  taxCountry: string;
  updatedAt?: string;
}

export type AnalyticsRange = "7d" | "30d" | "90d";
