import {
  ArrowUpRight,
  Code2,
  Globe,
  KeyRound,
  LayoutGrid,
  PlusCircle,
  ShieldCheck,
} from "lucide-react";
import { Link } from "react-router-dom";
import { PageHeading } from "../../components/ui/page-heading";
import { PUBLISHER_ENDPOINTS } from "../api";
import { BackendStatusBanner } from "../components/backend-status-banner";
import { IntegrationBadge, VerificationBadge } from "../components/status-badge";
import { usePublisherStore } from "../store";

export function PublisherOverviewPage() {
  const { publisherId, websites, placements, apiKeys } = usePublisherStore();
  const verifiedCount = websites.filter((w) => w.verificationStatus === "verified").length;
  const activeKeys = apiKeys.filter((k) => k.status !== "revoked").length;

  return (
    <>
      <PageHeading
        eyebrow="PUBLISHER PORTAL"
        title="Website Owner Overview"
        description="Register your websites, verify domain ownership, configure ad placements, and inspect integration snippets in one place."
        action={
          <Link className="button button-primary" to="/publisher/websites/new">
            <PlusCircle size={15} />
            Add Website
          </Link>
        }
      />

      <BackendStatusBanner
        endpoint={PUBLISHER_ENDPOINTS.websites}
        queryKeySuffix="overview-websites"
      />

      <div className="pub-grid-4" style={{ marginBottom: 22 }}>
        <div className="pub-stat-card">
          <div className="pub-stat-label">REGISTERED WEBSITES</div>
          <div className="pub-stat-value">{websites.length}</div>
          <div className="pub-stat-meta">{verifiedCount} verified domains</div>
        </div>
        <div className="pub-stat-card">
          <div className="pub-stat-label">AD PLACEMENTS</div>
          <div className="pub-stat-value">{placements.length}</div>
          <div className="pub-stat-meta">Saved in backend workspace</div>
        </div>
        <div className="pub-stat-card">
          <div className="pub-stat-label">API CREDENTIALS</div>
          <div className="pub-stat-value">{activeKeys}</div>
          <div className="pub-stat-meta">Publisher ID: {publisherId}</div>
        </div>
        <div className="pub-stat-card">
          <div className="pub-stat-label">ESTIMATED BALANCE</div>
          <div className="pub-stat-value">--</div>
          <div className="pub-stat-meta">Waiting for ledger API</div>
        </div>
      </div>

      <section className="pub-grid-2" style={{ marginBottom: 24 }}>
        <div className="pub-card">
          <div className="pub-card-header">
            <div>
              <h2 className="pub-card-title">Onboarding Checklist</h2>
              <p className="pub-card-sub">Follow these steps to prepare a site for Northstar delivery.</p>
            </div>
          </div>
          <div className="settings-list">
            <Link to="/publisher/websites/new" className="settings-row">
              <div className="settings-icon"><Globe size={17} /></div>
              <div>
                <h2>1. Register your website</h2>
                <p>Add domain, category, country, and primary language.</p>
              </div>
              <ArrowUpRight size={16} style={{ marginLeft: "auto", color: "#64748b" }} />
            </Link>
            <Link to="/publisher/verification" className="settings-row">
              <div className="settings-icon"><ShieldCheck size={17} /></div>
              <div>
                <h2>2. Verify domain ownership</h2>
                <p>Complete DNS TXT, HTML meta tag, or file verification.</p>
              </div>
              <ArrowUpRight size={16} style={{ marginLeft: "auto", color: "#64748b" }} />
            </Link>
            <Link to="/publisher/placements" className="settings-row">
              <div className="settings-icon"><LayoutGrid size={17} /></div>
              <div>
                <h2>3. Design ad placements</h2>
                <p>Create banner, native, video, in-feed, or responsive slots.</p>
              </div>
              <ArrowUpRight size={16} style={{ marginLeft: "auto", color: "#64748b" }} />
            </Link>
            <Link to="/publisher/integrations" className="settings-row">
              <div className="settings-icon"><Code2 size={17} /></div>
              <div>
                <h2>4. Install SDK &amp; inspect API keys</h2>
                <p>Copy JavaScript, HTML, React, or server-side REST snippets.</p>
              </div>
              <ArrowUpRight size={16} style={{ marginLeft: "auto", color: "#64748b" }} />
            </Link>
          </div>
        </div>

        <div className="pub-card">
          <div className="pub-card-header">
            <div>
              <h2 className="pub-card-title">Your Websites</h2>
              <p className="pub-card-sub">Current verification and integration status.</p>
            </div>
            <Link className="button button-secondary button-sm" to="/publisher/websites">
              Manage all
            </Link>
          </div>

          {websites.length === 0 ? (
            <div className="pub-empty">
              <h3>No websites yet</h3>
              <p>Add your first domain to generate verification tokens and placement snippets.</p>
              <Link className="button button-primary" to="/publisher/websites/new">
                Add Website
              </Link>
            </div>
          ) : (
            <div className="pub-table-wrap">
              <table className="pub-table">
                <thead>
                  <tr>
                    <th>Website</th>
                    <th>Verification</th>
                    <th>Integration</th>
                  </tr>
                </thead>
                <tbody>
                  {websites.slice(0, 5).map((site) => (
                    <tr key={site.id}>
                      <td>
                        <strong>{site.name}</strong>
                        <div className="pub-hint">{site.domain}</div>
                      </td>
                      <td>
                        <VerificationBadge status={site.verificationStatus} />
                      </td>
                      <td>
                        <IntegrationBadge status={site.integrationStatus} />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>
      </section>

      <div className="callout">
        <KeyRound size={16} style={{ flex: "none", marginTop: 2 }} />
        <div>
          <strong>Security &amp; data honesty:</strong> Publisher analytics, earnings, and verification confirmations come strictly from the backend once connected. Browser-side SDK tags never expose server API secrets.
        </div>
      </div>
    </>
  );
}
