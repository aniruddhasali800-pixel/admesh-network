import { featureCatalog } from "../features";
import { FeatureCard } from "../components/ui/feature-card";
import { PageHeading } from "../components/ui/page-heading";

export function FinancePage() {
  const items = featureCatalog.filter((item) => ["wallets", "payments", "earnings", "payouts"].includes(item.id));
  const billing = { id: "billing", title: "Billing and invoices", summary: "Review campaign spend, invoices, adjustments, and billing periods.", group: "advertiser" as const, state: "needs-api" as const };
  return <><PageHeading eyebrow="FINANCIAL WORKSPACE" title="Finance" description="The future home for advertiser deposits, campaign billing, publisher earnings, and payouts." /><div className="finance-banner"><div className="finance-mark">$</div><div><strong>Financial records will come from the backend ledger.</strong><p>This frontend will not calculate billable spend or mark payments successful.</p></div></div><div className="feature-grid">{[...items, billing].map((item) => <FeatureCard key={item.id} feature={item} />)}</div></>;
}
