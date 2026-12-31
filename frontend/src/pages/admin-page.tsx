import { ShieldCheck } from "lucide-react";
import { featureCatalog } from "../features";
import { FeatureCard } from "../components/ui/feature-card";
import { PageHeading } from "../components/ui/page-heading";

export function AdminPage() {
  const items = featureCatalog.filter((item) => ["moderation", "fraud", "support"].includes(item.id));
  const audits = { id: "audit", title: "Audit and security activity", summary: "Review administrative actions, account changes, and security events.", group: "platform" as const, state: "needs-api" as const };
  return <><PageHeading eyebrow="PLATFORM OPERATIONS" title="Review center" description="Platform staff can review network accounts, inventory, creatives, and disputes here." /><div className="callout callout-purple"><ShieldCheck size={18} /><span>Administrator permissions must be enforced by the backend. A frontend route is not an authorization boundary.</span></div><div className="feature-grid">{[...items, audits].map((item) => <FeatureCard key={item.id} feature={item} />)}</div></>;
}
