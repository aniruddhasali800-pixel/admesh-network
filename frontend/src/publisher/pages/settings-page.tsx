import { KeyRound, ServerCog, ShieldCheck } from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import { Link } from "react-router-dom";
import { PageHeading } from "../../components/ui/page-heading";
import { useBackendHealth } from "../api";
import { usePublisherStore } from "../store";

export function PublisherSettingsPage() {
  const { publisherId, profile, websites, placements, backendConnected, updateProfile } =
    usePublisherStore();
  const health = useBackendHealth();

  const [displayName, setDisplayName] = useState(profile?.display_name ?? "");
  const [contactEmail, setContactEmail] = useState(profile?.contact_email ?? "");
  const [country, setCountry] = useState(profile?.country ?? "");
  const [emailNotifications, setEmailNotifications] = useState(
    profile?.settings.email_notifications ?? false
  );
  const [autoVerifyRetry, setAutoVerifyRetry] = useState(
    profile?.settings.auto_verify_retry ?? false
  );
  const [saving, setSaving] = useState(false);
  const [feedback, setFeedback] = useState<string | null>(null);

  useEffect(() => {
    if (!profile) return;
    setDisplayName(profile.display_name);
    setContactEmail(profile.contact_email ?? "");
    setCountry(profile.country);
    setEmailNotifications(profile.settings.email_notifications);
    setAutoVerifyRetry(profile.settings.auto_verify_retry);
  }, [profile]);

  async function handleSave(e: FormEvent) {
    e.preventDefault();
    setSaving(true);
    setFeedback(null);
    try {
      await updateProfile({
        display_name: displayName,
        contact_email: contactEmail.trim() ? contactEmail.trim() : null,
        country,
        settings: {
          default_currency: profile?.settings.default_currency ?? "USD",
          auto_verify_retry: autoVerifyRetry,
          email_notifications: emailNotifications,
          webhook_url: profile?.settings.webhook_url ?? null,
        },
      });
      setFeedback("Saved publisher profile to the Rust backend.");
    } catch (err) {
      setFeedback(err instanceof Error ? err.message : "Failed to save publisher profile.");
    } finally {
      setSaving(false);
    }
  }

  const rows = [
    {
      icon: ShieldCheck,
      title: "Publisher identity & tenancy",
      body: `Publisher ID: ${publisherId}${profile ? ` (status: ${profile.status})` : ""}. Backend verifies organization ownership on every request.`,
      chip: backendConnected ? "Connected" : "Offline",
    },
    {
      icon: ServerCog,
      title: "Backend API connection",
      body: health.isSuccess
        ? `Connected to ${health.data.service} (${health.data.status}). Publisher routes active at /api/v1/publishers/*.`
        : `API base: ${import.meta.env.VITE_API_BASE_URL || "Vite /api proxy -> http://localhost:8080"} (currently offline).`,
      chip: health.isSuccess ? "Reachable" : "Offline",
    },
    {
      icon: KeyRound,
      title: "Workspace inventory summary",
      body: `${websites.length} website(s) and ${placements.length} placement(s) loaded from the backend.`,
      chip: "Live",
    },
  ];

  return (
    <>
      <PageHeading
        eyebrow="PUBLISHER WORKSPACE"
        title="Publisher Settings"
        description="Manage your publisher profile, notification preferences, and inspect backend connectivity."
        action={
          <Link className="button button-secondary" to="/publisher/api-keys">
            Manage API Keys
          </Link>
        }
      />

      <section className="pub-card" style={{ marginBottom: 20, maxWidth: 820 }}>
        <div className="pub-card-header">
          <div>
            <h2 className="pub-card-title">Publisher Profile (PATCH /api/v1/publishers/profile)</h2>
            <p className="pub-card-sub">Persisted via the Rust backend.</p>
          </div>
        </div>
        <form onSubmit={(e) => void handleSave(e)} className="pub-form-grid">
          <div className="pub-field">
            <label className="pub-label" htmlFor="pub-display-name">Display Name</label>
            <input
              id="pub-display-name"
              className="pub-input"
              required
              value={displayName}
              onChange={(e) => setDisplayName(e.target.value)}
            />
          </div>
          <div className="pub-field">
            <label className="pub-label" htmlFor="pub-email">Contact Email</label>
            <input
              id="pub-email"
              type="email"
              className="pub-input"
              placeholder="owner@example.com"
              value={contactEmail}
              onChange={(e) => setContactEmail(e.target.value)}
            />
          </div>
          <div className="pub-field">
            <label className="pub-label" htmlFor="pub-country">Country</label>
            <input
              id="pub-country"
              className="pub-input"
              placeholder="United States"
              value={country}
              onChange={(e) => setCountry(e.target.value)}
            />
          </div>
          <div className="pub-field full">
            <div className="pub-check-list">
              <label className="pub-check-item">
                <input
                  type="checkbox"
                  checked={emailNotifications}
                  onChange={(e) => setEmailNotifications(e.target.checked)}
                />
                <span>Email notifications for domain verification events</span>
              </label>
              <label className="pub-check-item">
                <input
                  type="checkbox"
                  checked={autoVerifyRetry}
                  onChange={(e) => setAutoVerifyRetry(e.target.checked)}
                />
                <span>Allow automatic retry of pending domain verification checks</span>
              </label>
            </div>
          </div>
          <div className="pub-field full" style={{ flexDirection: "row", alignItems: "center", gap: 12 }}>
            <button type="submit" className="button button-primary" disabled={saving || !backendConnected}>
              {saving ? "Saving..." : "Save Profile"}
            </button>
            {feedback && <span className="pub-hint">{feedback}</span>}
          </div>
        </form>
      </section>

      <div className="settings-list">
        {rows.map(({ icon: Icon, title, body, chip }) => (
          <article className="settings-row" key={title}>
            <div className="settings-icon">
              <Icon size={18} />
            </div>
            <div>
              <h2>{title}</h2>
              <p>{body}</p>
            </div>
            <span className="status-chip planned">{chip}</span>
          </article>
        ))}
      </div>
    </>
  );
}
