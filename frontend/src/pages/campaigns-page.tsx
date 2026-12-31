import { Plus } from "lucide-react";
import { featureCatalog } from "../features";
import { FeatureCard } from "../components/ui/feature-card";
import { PageHeading } from "../components/ui/page-heading";

export function CampaignsPage() {
  const items = featureCatalog.filter((item) => ["campaigns", "creatives", "targeting", "wallets"].includes(item.id));
  return <><PageHeading eyebrow="ADVERTISER WORKSPACE" title="Campaigns" description="Plan campaigns, prepare creatives, set targeting, and review budget readiness." action={<button className="button button-primary" disabled title="Campaign API is not implemented yet"><Plus size={16} /> New campaign</button>} /><div className="callout"><strong>Campaign API is not connected yet.</strong> Creation and budget actions stay disabled until the backend supports them.</div><div className="feature-grid">{items.map((item) => <FeatureCard key={item.id} feature={item} />)}</div></>;
}
