import { AlertTriangle, CheckCircle2, FileCode, Globe, RefreshCw, ShieldCheck } from "lucide-react";
import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { PageHeading } from "../../components/ui/page-heading";
import { PUBLISHER_ENDPOINTS } from "../api";
import { BackendStatusBanner } from "../components/backend-status-banner";
import { CodeBlock } from "../components/code-block";
import { CopyButton } from "../components/copy-button";
import { VerificationBadge } from "../components/status-badge";
import { usePublisherStore } from "../store";

export function PublisherVerificationPage() {
  const {
    websites,
    verificationInstructionsBySite,
    verificationSnapshotsBySite,
    startVerificationChallenge,
    loadVerificationSnapshot,
    runVerificationCheck,
  } = usePublisherStore();

  const [selectedId, setSelectedId] = useState<string>(websites[0]?.id ?? "");
  const [method, setMethod] = useState<"dns_txt" | "http_file">("dns_txt");
  const [issuing, setIssuing] = useState(false);
  const [checking, setChecking] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const activeSite = websites.find((w) => w.id === selectedId) ?? websites[0] ?? null;
  const activeSiteId = activeSite?.id;

  useEffect(() => {
    if (!activeSiteId) return;
    void loadVerificationSnapshot(activeSiteId).catch(() => undefined);
  }, [activeSiteId, loadVerificationSnapshot]);

  const instructions = activeSite ? verificationInstructionsBySite[activeSite.id] : undefined;
  const snapshot = activeSite ? verificationSnapshotsBySite[activeSite.id] : undefined;

  async function handleIssueChallenge(nextMethod: "dns_txt" | "http_file") {
    if (!activeSite) return;
    setMethod(nextMethod);
    setError(null);
    setIssuing(true);
    try {
      await startVerificationChallenge(activeSite.id, nextMethod);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to issue verification challenge.");
    } finally {
      setIssuing(false);
    }
  }

  async function handleVerifyClick() {
    if (!activeSite) return;
    setError(null);
    setChecking(true);
    try {
      await runVerificationCheck(activeSite.id);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Verification check failed.");
    } finally {
      setChecking(false);
    }
  }

  const displayStatus = snapshot?.challenge?.status ?? activeSite?.verificationStatus ?? "unverified";

  return (
    <>
      <PageHeading
        eyebrow="DOMAIN OWNERSHIP"
        title="Domain Verification Wizard"
        description="Generate a cryptographic challenge and verify domain ownership via DNS TXT record or HTTP verification file."
      />

      <BackendStatusBanner
        endpoint={PUBLISHER_ENDPOINTS.domains}
        queryKeySuffix="domain-verification"
      />

      {error && (
        <div className="pub-banner danger">
          <span>{error}</span>
        </div>
      )}

      {!activeSite ? (
        <div className="pub-empty">
          <Globe size={28} />
          <h3>No website selected</h3>
          <p>Register a website first to generate a domain verification challenge.</p>
          <Link className="button button-primary" to="/publisher/websites/new">
            Add Website
          </Link>
        </div>
      ) : (
        <div className="pub-grid-2">
          <section className="pub-card">
            <div className="pub-card-header">
              <div>
                <h2 className="pub-card-title">Step 1: Choose Website &amp; Issue Challenge</h2>
                <p className="pub-card-sub">
                  Pick DNS TXT or HTTP file verification and issue a signed 24-hour challenge token.
                </p>
              </div>
              <VerificationBadge status={displayStatus} />
            </div>

            <div className="pub-field" style={{ marginBottom: 16 }}>
              <label className="pub-label" htmlFor="verify-site-select">Website</label>
              <select
                id="verify-site-select"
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

            <div className="pub-tabs" role="tablist" aria-label="Verification method">
              <button
                type="button"
                role="tab"
                aria-selected={method === "dns_txt"}
                className={`pub-tab ${method === "dns_txt" ? "active" : ""}`}
                onClick={() => setMethod("dns_txt")}
              >
                DNS TXT Record
              </button>
              <button
                type="button"
                role="tab"
                aria-selected={method === "http_file"}
                className={`pub-tab ${method === "http_file" ? "active" : ""}`}
                onClick={() => setMethod("http_file")}
              >
                HTTP Verification File
              </button>
            </div>

            <div style={{ marginBottom: 16 }}>
              <button
                type="button"
                className="button button-primary"
                disabled={issuing}
                onClick={() => void handleIssueChallenge(method)}
              >
                <ShieldCheck size={14} />
                {issuing ? "Generating token..." : "Generate / Rotate Challenge Token"}
              </button>
            </div>

            {instructions && instructions.method === "dns_txt" && (
              <div style={{ display: "grid", gap: 12 }}>
                <p className="pub-card-sub">
                  Add this TXT record to your DNS zone for <strong>{activeSite.domain}</strong>:
                </p>
                <div className="pub-table-wrap">
                  <table className="pub-table">
                    <tbody>
                      <tr>
                        <th>Record Type</th>
                        <td><code>{instructions.dns_record_type ?? "TXT"}</code></td>
                        <td />
                      </tr>
                      <tr>
                        <th>Host / Name</th>
                        <td><code>{instructions.dns_host}</code></td>
                        <td><CopyButton value={instructions.dns_host ?? ""} /></td>
                      </tr>
                      <tr>
                        <th>Value</th>
                        <td><code style={{ wordBreak: "break-all" }}>{instructions.dns_value}</code></td>
                        <td><CopyButton value={instructions.dns_value ?? ""} /></td>
                      </tr>
                    </tbody>
                  </table>
                </div>
              </div>
            )}

            {instructions && instructions.method === "http_file" && (
              <div style={{ display: "grid", gap: 12 }}>
                <p className="pub-card-sub">
                  Host a plain UTF-8 file at the exact URL below (SSRF-protected check fetches only public HTTPS origins):
                </p>
                <div className="module-api" style={{ marginTop: 0 }}>
                  <span>URL</span>
                  <code>{instructions.http_file_url}</code>
                  <CopyButton value={instructions.http_file_url ?? ""} />
                </div>
                <CodeBlock
                  title=".well-known/adnetwork-verification.txt"
                  code={instructions.http_file_content ?? ""}
                />
              </div>
            )}

            {!instructions && (
              <p className="pub-hint">
                Click <strong>Generate / Rotate Challenge Token</strong> to request a new high-entropy challenge from the backend (only its SHA-256 hash is stored on the server).
              </p>
            )}
          </section>

          <section className="pub-card">
            <div className="pub-card-header">
              <div>
                <h2 className="pub-card-title">Step 2: Verification Check &amp; History</h2>
                <p className="pub-card-sub">
                  Only the Rust backend can mark a domain verified after DNS/HTTP confirmation.
                </p>
              </div>
            </div>

            <div className="settings-list" style={{ marginBottom: 16 }}>
              <div className="settings-row">
                <div className="settings-icon">
                  {displayStatus === "verified" ? (
                    <CheckCircle2 size={18} />
                  ) : displayStatus === "failed" || displayStatus === "expired" ? (
                    <AlertTriangle size={18} />
                  ) : (
                    <ShieldCheck size={18} />
                  )}
                </div>
                <div>
                  <h2>Current state: {displayStatus.toUpperCase()}</h2>
                  <p>
                    {activeSite.verificationMessage ??
                      snapshot?.challenge?.last_error ??
                      "Issue a challenge token, publish it, then run a verification check."}
                  </p>
                </div>
              </div>
            </div>

            <button
              type="button"
              className="button button-primary"
              disabled={checking}
              onClick={() => void handleVerifyClick()}
            >
              <RefreshCw size={14} />
              {checking ? "Checking DNS/HTTP..." : "Run Verification Check"}
            </button>

            {snapshot && snapshot.history.length > 0 && (
              <div style={{ marginTop: 20 }}>
                <h3 className="pub-card-title" style={{ marginBottom: 10 }}>
                  Recent Verification Attempts
                </h3>
                <div className="pub-table-wrap">
                  <table className="pub-table">
                    <thead>
                      <tr>
                        <th>Method</th>
                        <th>Outcome</th>
                        <th>Detail</th>
                      </tr>
                    </thead>
                    <tbody>
                      {snapshot.history.map((entry) => (
                        <tr key={entry.id}>
                          <td><code>{entry.method}</code></td>
                          <td>{entry.outcome}</td>
                          <td className="pub-hint">{entry.detail ?? "—"}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </div>
            )}

            <div style={{ marginTop: 22 }}>
              <h3 className="pub-card-title" style={{ marginBottom: 10 }}>
                <FileCode size={15} style={{ verticalAlign: "text-bottom", marginRight: 6 }} />
                Troubleshooting Guide
              </h3>
              <ul style={{ margin: 0, paddingLeft: 18, color: "#475569", fontSize: 12.5, lineHeight: 1.7 }}>
                <li>
                  <strong>DNS propagation:</strong> TXT records on <code>_adnetwork-verification.{activeSite.domain}</code> may take several minutes to propagate.
                </li>
                <li>
                  <strong>SSRF &amp; redirects:</strong> The backend blocks loopback, private IPs, metadata endpoints, and unsafe redirects when checking HTTP files.
                </li>
                <li>
                  <strong>Challenge expiry:</strong> Challenges expire after 24 hours; generate a new token if expired.
                </li>
              </ul>
            </div>
          </section>
        </div>
      )}
    </>
  );
}
