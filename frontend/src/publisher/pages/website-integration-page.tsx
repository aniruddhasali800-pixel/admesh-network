import { Activity, CheckCircle2, Globe, RefreshCw, ShieldAlert } from "lucide-react";
import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { PageHeading } from "../../components/ui/page-heading";
import { probeEndpoint, PUBLISHER_ENDPOINTS, useBackendHealth, type EndpointProbeResult } from "../api";
import { BackendStatusBanner } from "../components/backend-status-banner";
import { CodeBlock } from "../components/code-block";
import { CopyButton } from "../components/copy-button";
import { IntegrationBadge, VerificationBadge } from "../components/status-badge";
import { usePublisherStore } from "../store";

type SnippetTab = "js" | "html" | "react" | "rest" | "config";

export function PublisherIntegrationsPage() {
  const { websites, placements, websiteConfigsBySite, loadWebsiteConfig } = usePublisherStore();
  const [selectedId, setSelectedId] = useState<string>(websites[0]?.id ?? "");
  const [tab, setTab] = useState<SnippetTab>("config");
  const [diagResult, setDiagResult] = useState<EndpointProbeResult | null>(null);
  const [runningDiag, setRunningDiag] = useState(false);

  const health = useBackendHealth();
  const activeSite = websites.find((w) => w.id === selectedId) ?? websites[0] ?? null;
  const activeSiteId = activeSite?.id;
  const sitePlacements = activeSite
    ? placements.filter((p) => p.websiteId === activeSite.id)
    : [];
  const samplePlacement = sitePlacements[0]?.id ?? "plc_create_placement_first";
  const liveConfig = activeSite ? websiteConfigsBySite[activeSite.id] : undefined;

  useEffect(() => {
    if (!activeSiteId) return;
    void loadWebsiteConfig(activeSiteId).catch(() => undefined);
  }, [activeSiteId, loadWebsiteConfig]);

  async function runDiagnostics() {
    setRunningDiag(true);
    try {
      const [deliveryRes] = await Promise.all([
        probeEndpoint(PUBLISHER_ENDPOINTS.delivery),
        activeSiteId ? loadWebsiteConfig(activeSiteId).catch(() => undefined) : Promise.resolve(),
      ]);
      setDiagResult(deliveryRes);
    } finally {
      setRunningDiag(false);
    }
  }

  return (
    <>
      <PageHeading
        eyebrow="SDK & API INTEGRATION"
        title="Website Integration"
        description="Inspect database-generated website configuration JSON, copy browser-safe SDK snippets, and run live backend diagnostics."
      />

      <BackendStatusBanner
        endpoint={PUBLISHER_ENDPOINTS.websites}
        queryKeySuffix="website-integration"
      />

      {!activeSite ? (
        <div className="pub-empty">
          <Globe size={28} />
          <h3>No website registered</h3>
          <p>Add a website to obtain a Website ID, Publisher ID, live config JSON, and snippets.</p>
          <Link className="button button-primary" to="/publisher/websites/new">
            Add Website
          </Link>
        </div>
      ) : (
        <>
          <div className="pub-grid-2" style={{ marginBottom: 20 }}>
            <section className="pub-card">
              <div className="pub-card-header">
                <div>
                  <h2 className="pub-card-title">Website Identifiers &amp; SDK</h2>
                  <p className="pub-card-sub">Generated from backend records (config v{liveConfig?.config_version ?? activeSite.configVersion}).</p>
                </div>
                <IntegrationBadge status={activeSite.integrationStatus} />
              </div>

              <div className="pub-field" style={{ marginBottom: 14 }}>
                <label className="pub-label" htmlFor="int-site-select">Select Website</label>
                <select
                  id="int-site-select"
                  className="pub-select"
                  value={activeSite.id}
                  onChange={(e) => setSelectedId(e.target.value)}
                >
                  {websites.map((w) => (
                    <option key={w.id} value={w.id}>
                      {w.name} ({w.domain})
                    </option>
                  ))}
                </select>
              </div>

              <div className="pub-table-wrap">
                <table className="pub-table">
                  <tbody>
                    <tr>
                      <th>Website ID</th>
                      <td><code>{activeSite.id}</code></td>
                      <td><CopyButton value={activeSite.id} /></td>
                    </tr>
                    <tr>
                      <th>Publisher ID</th>
                      <td><code>{activeSite.publisherId}</code></td>
                      <td><CopyButton value={activeSite.publisherId} /></td>
                    </tr>
                    <tr>
                      <th>Ad Delivery</th>
                      <td>
                        <code>{liveConfig?.ad_delivery_enabled ? "enabled" : "disabled (ad delivery planned later)"}</code>
                      </td>
                      <td />
                    </tr>
                    <tr>
                      <th>Domain State</th>
                      <td><VerificationBadge status={activeSite.verificationStatus} /></td>
                      <td />
                    </tr>
                  </tbody>
                </table>
              </div>
            </section>

            <section className="pub-card">
              <div className="pub-card-header">
                <div>
                  <h2 className="pub-card-title">Connection Diagnostics</h2>
                  <p className="pub-card-sub">Checks backend health, live website config endpoint, and delivery readiness.</p>
                </div>
              </div>

              <div className="settings-list" style={{ marginBottom: 14 }}>
                <div className="settings-row">
                  <div className="settings-icon"><Activity size={17} /></div>
                  <div>
                    <h2>API Health (/api/v1/health)</h2>
                    <p>
                      {health.isLoading
                        ? "Checking backend health..."
                        : health.isSuccess
                          ? `Reachable (${health.data.service}: ${health.data.status})`
                          : "Backend API offline or unreachable on /api/v1/health"}
                    </p>
                  </div>
                </div>
                <div className="settings-row">
                  <div className="settings-icon"><CheckCircle2 size={17} /></div>
                  <div>
                    <h2>Config &amp; Delivery Status</h2>
                    <p>
                      {liveConfig
                        ? `Loaded live config v${liveConfig.config_version} (${liveConfig.placements.length} enabled placement(s)). `
                        : ""}
                      {diagResult
                        ? `Delivery route ${PUBLISHER_ENDPOINTS.delivery}: HTTP ${diagResult.status ?? "N/A"} (${diagResult.code}).`
                        : "Click Run Diagnostics to probe /api/v1/ads and refresh live config."}
                    </p>
                  </div>
                </div>
              </div>

              <button
                type="button"
                className="button button-primary"
                disabled={runningDiag}
                onClick={() => void runDiagnostics()}
              >
                <RefreshCw size={14} />
                {runningDiag ? "Testing..." : "Run Diagnostics"}
              </button>
            </section>
          </div>

          <section className="pub-card">
            <div className="pub-card-header">
              <div>
                <h2 className="pub-card-title">Live Config &amp; Installation Snippets</h2>
                <p className="pub-card-sub">
                  Browser-side snippets use public Website/Placement IDs only. Server-side REST requests require private credentials stored on your server.
                </p>
              </div>
            </div>

            <div className="pub-tabs" role="tablist" aria-label="Integration method">
              {(
                [
                  { id: "config", label: "Live Config JSON" },
                  { id: "js", label: "JavaScript" },
                  { id: "html", label: "HTML" },
                  { id: "react", label: "React" },
                  { id: "rest", label: "REST API (Server)" },
                ] as { id: SnippetTab; label: string }[]
              ).map((item) => (
                <button
                  key={item.id}
                  type="button"
                  role="tab"
                  aria-selected={tab === item.id}
                  className={`pub-tab ${tab === item.id ? "active" : ""}`}
                  onClick={() => setTab(item.id)}
                >
                  {item.label}
                </button>
              ))}
            </div>

            {tab === "config" && (
              <CodeBlock
                title={`GET /api/v1/publishers/websites/${activeSite.id}/config`}
                code={
                  liveConfig
                    ? JSON.stringify(liveConfig, null, 2)
                    : "// Connect to the backend to load live database-backed configuration."
                }
              />
            )}

            {tab === "js" && (
              <CodeBlock
                title="Browser-side JavaScript (Public Website ID + Placement ID)"
                code={`// Browser-safe configuration: uses public IDs only (never put API secrets here).
window.NorthstarAds = window.NorthstarAds || [];
window.NorthstarAds.push({
  publisherId: "${activeSite.publisherId}",
  websiteId: "${activeSite.id}",
  placementId: "${samplePlacement}",
  container: "#northstar-slot",
});`}
              />
            )}

            {tab === "html" && (
              <CodeBlock
                title="HTML Container & Script Tag"
                code={`<!-- Place inside your page body where the ad slot should render -->
<div
  id="northstar-slot"
  data-publisher-id="${activeSite.publisherId}"
  data-website-id="${activeSite.id}"
  data-placement-id="${samplePlacement}"
></div>
<script
  async
  src="https://cdn.example-northstar.invalid/sdk/v1/loader.js"
  data-website-id="${activeSite.id}"
></script>`}
              />
            )}

            {tab === "react" && (
              <CodeBlock
                title="React Component Integration"
                code={`import { useEffect, useRef } from "react";

export function NorthstarAdSlot() {
  const slotRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const config = {
      publisherId: "${activeSite.publisherId}",
      websiteId: "${activeSite.id}",
      placementId: "${samplePlacement}",
    };
    if (slotRef.current) {
      slotRef.current.dataset.placementId = config.placementId;
    }
  }, []);

  return <div ref={slotRef} data-website-id="${activeSite.id}" />;
}`}
              />
            )}

            {tab === "rest" && (
              <div style={{ display: "grid", gap: 12 }}>
                <div className="pub-banner danger" style={{ marginBottom: 0 }}>
                  <ShieldAlert size={16} style={{ flex: "none", marginTop: 2 }} />
                  <div>
                    <strong>Server-side only:</strong> Never embed secret API keys in client-side JavaScript, HTML, or <code>VITE_*</code> environment variables.
                  </div>
                </div>
                <CodeBlock
                  title="Server-side REST Request (Backend Only)"
                  code={`curl -X GET "http://localhost:8080/api/v1/publishers/websites/${activeSite.id}/config" \\
  -H "Authorization: Bearer \${NORTHSTAR_SERVER_TOKEN}"`}
                />
              </div>
            )}
          </section>
        </>
      )}
    </>
  );
}
