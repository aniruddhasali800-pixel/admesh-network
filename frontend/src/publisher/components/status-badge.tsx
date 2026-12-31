import type {
  ApiKeyStatus,
  IntegrationStatus,
  PlacementStatus,
  VerificationStatus,
} from "../types";

export function VerificationBadge({ status }: { status: VerificationStatus }) {
  const map: Record<VerificationStatus, { cls: string; label: string }> = {
    unverified: { cls: "neutral", label: "Unverified" },
    pending: { cls: "warn", label: "Pending verification" },
    verified: { cls: "success", label: "Verified" },
    failed: { cls: "danger", label: "Verification failed" },
    expired: { cls: "warn", label: "Challenge expired" },
  };
  const cfg = map[status];
  return (
    <span className={`pub-badge ${cfg.cls}`}>
      <span className="pub-badge-dot" />
      {cfg.label}
    </span>
  );
}

export function IntegrationBadge({ status }: { status: IntegrationStatus }) {
  const map: Record<IntegrationStatus, { cls: string; label: string }> = {
    not_configured: { cls: "neutral", label: "Not configured" },
    pending_domain_verification: { cls: "warn", label: "Pending domain verification" },
    ready_for_sdk_integration: { cls: "success", label: "Ready for SDK integration" },
    configured_preview: { cls: "info", label: "Snippet copied (preview)" },
    needs_backend: { cls: "warn", label: "Waiting for backend" },
  };
  const cfg = map[status];
  return (
    <span className={`pub-badge ${cfg.cls}`}>
      <span className="pub-badge-dot" />
      {cfg.label}
    </span>
  );
}

export function PlacementBadge({ status }: { status: PlacementStatus }) {
  const map: Record<PlacementStatus, { cls: string; label: string }> = {
    enabled: { cls: "success", label: "Enabled" },
    disabled: { cls: "neutral", label: "Disabled" },
    pending_review: { cls: "warn", label: "Pending review" },
  };
  const cfg = map[status];
  return (
    <span className={`pub-badge ${cfg.cls}`}>
      <span className="pub-badge-dot" />
      {cfg.label}
    </span>
  );
}

export function ApiKeyBadge({ status }: { status: ApiKeyStatus }) {
  const map: Record<ApiKeyStatus, { cls: string; label: string }> = {
    preview_only: { cls: "info", label: "Frontend preview" },
    rotated_preview: { cls: "warn", label: "Rotated (preview)" },
    revoked: { cls: "danger", label: "Revoked" },
  };
  const cfg = map[status];
  return (
    <span className={`pub-badge ${cfg.cls}`}>
      <span className="pub-badge-dot" />
      {cfg.label}
    </span>
  );
}
