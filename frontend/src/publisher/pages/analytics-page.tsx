import { BarChart3 } from "lucide-react";
import { useState } from "react";
import { PageHeading } from "../../components/ui/page-heading";
import { PUBLISHER_ENDPOINTS } from "../api";
import { BackendStatusBanner } from "../components/backend-status-banner";
import { usePublisherStore } from "../store";
import type { AnalyticsRange } from "../types";

const DEMO_SERIES: Record<
  AnalyticsRange,
  {
    impressions: string;
    clicks: string;
    ctr: string;
    fillRate: string;
    estimatedEarnings: string;
    rpm: string;
    cpm: string;
    bars: { day: string; value: number }[];
  }
> = {
  "7d": {
    impressions: "42,810",
    clicks: "618",
    ctr: "1.44%",
    fillRate: "86.2%",
    estimatedEarnings: "$114.20",
    rpm: "$2.67",
    cpm: "$3.10",
    bars: [
      { day: "Mon", value: 52 },
      { day: "Tue", value: 64 },
      { day: "Wed", value: 58 },
      { day: "Thu", value: 78 },
      { day: "Fri", value: 84 },
      { day: "Sat", value: 49 },
      { day: "Sun", value: 61 },
    ],
  },
  "30d": {
    impressions: "184,900",
    clicks: "2,540",
    ctr: "1.37%",
    fillRate: "84.9%",
    estimatedEarnings: "$492.40",
    rpm: "$2.66",
    cpm: "$3.13",
    bars: [
      { day: "Wk 1", value: 62 },
      { day: "Wk 2", value: 71 },
      { day: "Wk 3", value: 80 },
      { day: "Wk 4", value: 88 },
    ],
  },
  "90d": {
    impressions: "512,300",
    clicks: "6,910",
    ctr: "1.35%",
    fillRate: "83.4%",
    estimatedEarnings: "$1,340.85",
    rpm: "$2.62",
    cpm: "$3.14",
    bars: [
      { day: "Mo 1", value: 55 },
      { day: "Mo 2", value: 74 },
      { day: "Mo 3", value: 92 },
    ],
  },
};

export function PublisherAnalyticsPage() {
  const { websites, placements } = usePublisherStore();
  const [range, setRange] = useState<AnalyticsRange>("7d");
  const [websiteFilter, setWebsiteFilter] = useState<string>("all");
  const [showDemoPreview, setShowDemoPreview] = useState<boolean>(false);

  const demo = DEMO_SERIES[range];

  return (
    <>
      <PageHeading
        eyebrow="PUBLISHER INSIGHTS"
        title="Publisher Analytics"
        description="Monitor impressions, clicks, CTR, fill rate, RPM, CPM, device mix, and geographic breakdown across your websites and placements."
      />

      <BackendStatusBanner
        endpoint={PUBLISHER_ENDPOINTS.analytics}
        queryKeySuffix="publisher-analytics"
      />

      <div className="pub-toolbar">
        <div className="pub-toolbar-group">
          <div className="pub-tabs" style={{ marginBottom: 0 }} role="tablist" aria-label="Date range">
            {(["7d", "30d", "90d"] as AnalyticsRange[]).map((r) => (
              <button
                key={r}
                type="button"
                role="tab"
                aria-selected={range === r}
                className={`pub-tab ${range === r ? "active" : ""}`}
                onClick={() => setRange(r)}
              >
                Last {r === "7d" ? "7 days" : r === "30d" ? "30 days" : "90 days"}
              </button>
            ))}
          </div>

          <select
            className="pub-select"
            style={{ width: "auto", minWidth: 200 }}
            aria-label="Filter analytics by website"
            value={websiteFilter}
            onChange={(e) => setWebsiteFilter(e.target.value)}
          >
            <option value="all">All registered websites</option>
            {websites.map((w) => (
              <option key={w.id} value={w.id}>
                {w.name}
              </option>
            ))}
          </select>
        </div>

        <label className="pub-check-item" style={{ background: "#fff" }}>
          <input
            type="checkbox"
            checked={showDemoPreview}
            onChange={(e) => setShowDemoPreview(e.target.checked)}
          />
          <span>Show layout preview (Demo data — not live)</span>
        </label>
      </div>

      {showDemoPreview && (
        <div className="pub-banner warn">
          <div>
            <strong>DEMO DATA — DESIGN PREVIEW ONLY:</strong> Figures shown below are synthetic sample numbers for layout inspection. Live telemetry requires <code>/api/v1/analytics</code> and validated impression/click pipelines.
          </div>
          <span className="pub-badge warn">DEMO DATA</span>
        </div>
      )}

      <div className="pub-grid-4" style={{ marginBottom: 16 }}>
        <div className="pub-stat-card">
          <div className="pub-stat-label">IMPRESSIONS</div>
          <div className="pub-stat-value">{showDemoPreview ? demo.impressions : "--"}</div>
          <div className="pub-stat-meta">{showDemoPreview ? "Demo sample" : "Waiting for tracking API"}</div>
        </div>
        <div className="pub-stat-card">
          <div className="pub-stat-label">CLICKS</div>
          <div className="pub-stat-value">{showDemoPreview ? demo.clicks : "--"}</div>
          <div className="pub-stat-meta">{showDemoPreview ? "Demo sample" : "Waiting for tracking API"}</div>
        </div>
        <div className="pub-stat-card">
          <div className="pub-stat-label">CTR</div>
          <div className="pub-stat-value">{showDemoPreview ? demo.ctr : "--"}</div>
          <div className="pub-stat-meta">Clicks / Impressions</div>
        </div>
        <div className="pub-stat-card">
          <div className="pub-stat-label">FILL RATE</div>
          <div className="pub-stat-value">{showDemoPreview ? demo.fillRate : "--"}</div>
          <div className="pub-stat-meta">Matched / Ad requests</div>
        </div>
      </div>

      <div className="pub-grid-3" style={{ marginBottom: 22 }}>
        <div className="pub-stat-card">
          <div className="pub-stat-label">ESTIMATED EARNINGS</div>
          <div className="pub-stat-value">{showDemoPreview ? demo.estimatedEarnings : "--"}</div>
          <div className="pub-stat-meta">{showDemoPreview ? "Demo sample" : "Ledger-backed when live"}</div>
        </div>
        <div className="pub-stat-card">
          <div className="pub-stat-label">RPM (REVENUE PER 1K IMPR.)</div>
          <div className="pub-stat-value">{showDemoPreview ? demo.rpm : "--"}</div>
          <div className="pub-stat-meta">{showDemoPreview ? "Demo sample" : "Waiting for analytics API"}</div>
        </div>
        <div className="pub-stat-card">
          <div className="pub-stat-label">CPM (COST PER 1K IMPR.)</div>
          <div className="pub-stat-value">{showDemoPreview ? demo.cpm : "--"}</div>
          <div className="pub-stat-meta">{showDemoPreview ? "Demo sample" : "Waiting for analytics API"}</div>
        </div>
      </div>

      {!showDemoPreview ? (
        <section className="report-placeholder" style={{ marginBottom: 22 }}>
          <BarChart3 size={28} />
          <h2>No live publisher analytics yet</h2>
          <p>
            Real impressions, clicks, CTR, fill rate, RPM, CPM, device breakdowns, and geographic statistics will appear here once <code>/api/v1/analytics</code> is implemented. Toggle <strong>Show layout preview (Demo data)</strong> above to inspect the chart and breakdown tables.
          </p>
        </section>
      ) : (
        <>
          <section className="pub-card" style={{ marginBottom: 20 }}>
            <div className="pub-card-header">
              <div>
                <h2 className="pub-card-title">Impression Trend (Demo Preview)</h2>
                <p className="pub-card-sub">Relative delivery volume over selected {range} window.</p>
              </div>
              <span className="pub-badge warn">DEMO DATA</span>
            </div>
            <div style={{ display: "flex", alignItems: "flex-end", gap: 16, height: 160, paddingTop: 12 }}>
              {demo.bars.map((bar) => (
                <div
                  key={bar.day}
                  style={{ flex: 1, display: "flex", flexDirection: "column", alignItems: "center", gap: 8, height: "100%", justifyContent: "flex-end" }}
                >
                  <div
                    style={{
                      width: "100%",
                      maxWidth: 56,
                      height: `${bar.value}%`,
                      borderRadius: "8px 8px 4px 4px",
                      background: "linear-gradient(180deg, #4166eb, #76ddc4)",
                    }}
                  />
                  <span style={{ fontSize: 11, color: "#64748b", fontWeight: 600 }}>{bar.day}</span>
                </div>
              ))}
            </div>
          </section>

          <div className="pub-grid-2" style={{ marginBottom: 20 }}>
            <section className="pub-card">
              <div className="pub-card-header">
                <div>
                  <h2 className="pub-card-title">Website Performance (Demo)</h2>
                </div>
                <span className="pub-badge warn">DEMO DATA</span>
              </div>
              <div className="pub-table-wrap">
                <table className="pub-table">
                  <thead>
                    <tr>
                      <th>Website</th>
                      <th>Impr.</th>
                      <th>CTR</th>
                      <th>RPM</th>
                    </tr>
                  </thead>
                  <tbody>
                    {websites.map((w, idx) => (
                      <tr key={w.id}>
                        <td>{w.name}</td>
                        <td>{idx === 0 ? demo.impressions : "0"}</td>
                        <td>{idx === 0 ? demo.ctr : "0.00%"}</td>
                        <td>{idx === 0 ? demo.rpm : "$0.00"}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </section>

            <section className="pub-card">
              <div className="pub-card-header">
                <div>
                  <h2 className="pub-card-title">Placement Performance (Demo)</h2>
                </div>
                <span className="pub-badge warn">DEMO DATA</span>
              </div>
              <div className="pub-table-wrap">
                <table className="pub-table">
                  <thead>
                    <tr>
                      <th>Placement</th>
                      <th>Format</th>
                      <th>Fill Rate</th>
                      <th>CPM</th>
                    </tr>
                  </thead>
                  <tbody>
                    {placements.map((p, idx) => (
                      <tr key={p.id}>
                        <td>{p.name}</td>
                        <td>{p.format}</td>
                        <td>{idx === 0 ? "88.4%" : "82.1%"}</td>
                        <td>{idx === 0 ? "$3.25" : "$2.80"}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </section>
          </div>

          <div className="pub-grid-2">
            <section className="pub-card">
              <div className="pub-card-header">
                <h2 className="pub-card-title">Device Statistics (Demo)</h2>
                <span className="pub-badge warn">DEMO DATA</span>
              </div>
              <div className="pub-table-wrap">
                <table className="pub-table">
                  <thead>
                    <tr>
                      <th>Device</th>
                      <th>Share</th>
                      <th>CTR</th>
                    </tr>
                  </thead>
                  <tbody>
                    <tr><td>Desktop</td><td>61%</td><td>1.28%</td></tr>
                    <tr><td>Mobile</td><td>34%</td><td>1.68%</td></tr>
                    <tr><td>Tablet</td><td>5%</td><td>1.12%</td></tr>
                  </tbody>
                </table>
              </div>
            </section>

            <section className="pub-card">
              <div className="pub-card-header">
                <h2 className="pub-card-title">Geographic Statistics (Demo)</h2>
                <span className="pub-badge warn">DEMO DATA</span>
              </div>
              <div className="pub-table-wrap">
                <table className="pub-table">
                  <thead>
                    <tr>
                      <th>Country</th>
                      <th>Impressions</th>
                      <th>RPM</th>
                    </tr>
                  </thead>
                  <tbody>
                    <tr><td>United States</td><td>54%</td><td>$3.45</td></tr>
                    <tr><td>United Kingdom</td><td>16%</td><td>$2.80</td></tr>
                    <tr><td>Germany</td><td>12%</td><td>$2.40</td></tr>
                    <tr><td>Other</td><td>18%</td><td>$1.45</td></tr>
                  </tbody>
                </table>
              </div>
            </section>
          </div>
        </>
      )}
    </>
  );
}
