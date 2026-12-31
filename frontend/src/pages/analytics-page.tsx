import { BarChart3 } from "lucide-react";
import { featureCatalog } from "../features";
import { FeatureCard } from "../components/ui/feature-card";
import { PageHeading } from "../components/ui/page-heading";

export function AnalyticsPage() {
  const items = featureCatalog.filter((item) => item.id === "analytics");
  const reports = { id: "reports", title: "Reports and exports", summary: "Build period reports for campaigns, websites, games, and earnings.", group: "workspace" as const, state: "needs-api" as const };
  return <><PageHeading eyebrow="INSIGHTS" title="Analytics" description="Campaign and publisher reporting will use validated delivery events and ledger-backed revenue." /><section className="report-placeholder"><BarChart3 size={24} /><h2>Reports will show up here</h2><p>Live metrics require reporting endpoints and validated event pipelines.</p><div className="placeholder-tags"><span>Spend</span><span>Fill rate</span><span>Impressions</span><span>Publisher revenue</span></div></section><div className="section-heading"><div><p className="eyebrow">REPORTING TOOLS</p><h2>Explore reporting</h2></div></div><div className="feature-grid">{[...items, reports].map((item) => <FeatureCard key={item.id} feature={item} />)}</div></>;
}
