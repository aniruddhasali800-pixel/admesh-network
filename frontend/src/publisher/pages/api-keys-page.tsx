import { KeyRound, PlusCircle, RefreshCw, ShieldAlert, Trash2 } from "lucide-react";
import { useState, type FormEvent } from "react";
import { PageHeading } from "../../components/ui/page-heading";
import { PUBLISHER_ENDPOINTS } from "../api";
import { BackendStatusBanner } from "../components/backend-status-banner";
import { ConfirmModal } from "../components/confirm-modal";
import { ApiKeyBadge } from "../components/status-badge";
import { usePublisherStore } from "../store";
import type { ApiKeyPermission, PublisherApiKey } from "../types";

const ALL_PERMISSIONS: { id: ApiKeyPermission; label: string }[] = [
  { id: "websites:read", label: "websites:read — List and inspect registered websites" },
  { id: "placements:read", label: "placements:read — Read ad placement definitions" },
  { id: "placements:write", label: "placements:write — Create and update placements" },
  { id: "analytics:read", label: "analytics:read — Query publisher performance metrics" },
  { id: "delivery:serve", label: "delivery:serve — Request ads from server-side integrations" },
  { id: "payouts:read", label: "payouts:read — Inspect publisher earnings and payout status" },
];

export function PublisherApiKeysPage() {
  const { apiKeys, createApiKeyPreview, rotateApiKeyPreview, revokeApiKeyPreview } =
    usePublisherStore();

  const [name, setName] = useState("");
  const [permissions, setPermissions] = useState<ApiKeyPermission[]>([
    "websites:read",
    "placements:read",
  ]);
  const [expiresAt, setExpiresAt] = useState("");
  const [revokingKey, setRevokingKey] = useState<PublisherApiKey | null>(null);
  const [rotatingKey, setRotatingKey] = useState<PublisherApiKey | null>(null);
  const [error, setError] = useState<string | null>(null);

  function togglePermission(perm: ApiKeyPermission) {
    setPermissions((prev) =>
      prev.includes(perm) ? prev.filter((p) => p !== perm) : [...prev, perm]
    );
  }

  function handleCreate(e: FormEvent) {
    e.preventDefault();
    if (!name.trim()) {
      setError("Enter a descriptive credential name.");
      return;
    }
    if (permissions.length === 0) {
      setError("Select at least one permission scope.");
      return;
    }
    setError(null);
    createApiKeyPreview({
      name,
      permissions,
      expiresAt: expiresAt || null,
    });
    setName("");
    setExpiresAt("");
  }

  return (
    <>
      <PageHeading
        eyebrow="CREDENTIALS & SECURITY"
        title="API Keys"
        description="Manage server-side credential definitions, permission scopes, expiration dates, and key rotation workflows."
      />

      <BackendStatusBanner
        endpoint={PUBLISHER_ENDPOINTS.apiKeys}
        queryKeySuffix="api-keys"
        title="Credential issuance preview"
      />

      <div className="pub-banner danger">
        <ShieldAlert size={16} style={{ flex: "none", marginTop: 2 }} />
        <div>
          <strong>No real secret keys are generated here:</strong> Key issuance, hashing, and storage must happen on the backend. This interface models credential metadata only and never writes secrets to browser storage.
        </div>
      </div>

      <div className="pub-grid-2" style={{ marginBottom: 22 }}>
        <section className="pub-card">
          <div className="pub-card-header">
            <div>
              <h2 className="pub-card-title">Create Credential Definition</h2>
              <p className="pub-card-sub">
                Choose least-privilege scopes for server-to-server requests.
              </p>
            </div>
          </div>

          <form onSubmit={handleCreate} style={{ display: "grid", gap: 14 }}>
            <div className="pub-field">
              <label className="pub-label" htmlFor="key-name">Credential Name</label>
              <input
                id="key-name"
                className="pub-input"
                required
                placeholder="e.g. Production Ad Server"
                value={name}
                onChange={(e) => setName(e.target.value)}
              />
            </div>

            <div className="pub-field">
              <label className="pub-label" htmlFor="key-expiry">Expiration Date (Optional)</label>
              <input
                id="key-expiry"
                type="date"
                className="pub-input"
                value={expiresAt}
                onChange={(e) => setExpiresAt(e.target.value)}
              />
            </div>

            <div className="pub-field">
              <span className="pub-label">Permissions &amp; Scopes</span>
              <div className="pub-check-list">
                {ALL_PERMISSIONS.map((perm) => (
                  <label key={perm.id} className="pub-check-item">
                    <input
                      type="checkbox"
                      checked={permissions.includes(perm.id)}
                      onChange={() => togglePermission(perm.id)}
                    />
                    <span>{perm.label}</span>
                  </label>
                ))}
              </div>
            </div>

            {error && <p className="pub-error">{error}</p>}

            <div>
              <button type="submit" className="button button-primary">
                <PlusCircle size={14} />
                Create Preview Credential
              </button>
            </div>
          </form>
        </section>

        <section className="pub-card">
          <div className="pub-card-header">
            <div>
              <h2 className="pub-card-title">Security Guidelines</h2>
              <p className="pub-card-sub">Keep browser-side SDK IDs separate from server API keys.</p>
            </div>
          </div>
          <div className="settings-list">
            <div className="settings-row">
              <div className="settings-icon"><KeyRound size={17} /></div>
              <div>
                <h2>Server-only secret storage</h2>
                <p>Store issued API keys in backend environment variables or a secret manager, never in frontend bundles.</p>
              </div>
            </div>
            <div className="settings-row">
              <div className="settings-icon"><RefreshCw size={17} /></div>
              <div>
                <h2>Zero-downtime rotation</h2>
                <p>Rotate credentials periodically and revoke superseded keys after deploying updated server configs.</p>
              </div>
            </div>
          </div>
        </section>
      </div>

      <div className="pub-table-wrap">
        <table className="pub-table">
          <thead>
            <tr>
              <th>Credential</th>
              <th>Scopes</th>
              <th>Status</th>
              <th>Expiration</th>
              <th>Last Used</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {apiKeys.map((item) => (
              <tr key={item.id}>
                <td>
                  <strong>{item.name}</strong>
                  <div className="pub-hint"><code>{item.maskedPreview}</code></div>
                </td>
                <td>
                  <div style={{ display: "flex", flexWrap: "wrap", gap: 4 }}>
                    {item.permissions.map((p) => (
                      <span key={p} className="pub-badge neutral">{p}</span>
                    ))}
                  </div>
                </td>
                <td>
                  <ApiKeyBadge status={item.status} />
                </td>
                <td>{item.expiresAt ?? "No expiration"}</td>
                <td>{item.lastUsedAt ?? "Never (preview)"}</td>
                <td>
                  <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                    <button
                      type="button"
                      className="button button-secondary button-sm"
                      disabled={item.status === "revoked"}
                      onClick={() => setRotatingKey(item)}
                    >
                      <RefreshCw size={12} />
                      Rotate
                    </button>
                    <button
                      type="button"
                      className="button button-danger button-sm"
                      disabled={item.status === "revoked"}
                      onClick={() => setRevokingKey(item)}
                    >
                      <Trash2 size={12} />
                      Revoke
                    </button>
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <ConfirmModal
        open={Boolean(rotatingKey)}
        title="Rotate preview credential?"
        description={
          rotatingKey
            ? `Rotating "${rotatingKey.name}" updates its preview identifier suffix. Real secret generation requires backend key APIs.`
            : ""
        }
        confirmLabel="Rotate Credential"
        onCancel={() => setRotatingKey(null)}
        onConfirm={() => {
          if (rotatingKey) rotateApiKeyPreview(rotatingKey.id);
          setRotatingKey(null);
        }}
      />

      <ConfirmModal
        open={Boolean(revokingKey)}
        title="Revoke credential?"
        description={
          revokingKey
            ? `Revoking "${revokingKey.name}" disables it in your workspace. Server requests using a revoked key will fail.`
            : ""
        }
        confirmLabel="Revoke Key"
        danger
        onCancel={() => setRevokingKey(null)}
        onConfirm={() => {
          if (revokingKey) revokeApiKeyPreview(revokingKey.id);
          setRevokingKey(null);
        }}
      />
    </>
  );
}
