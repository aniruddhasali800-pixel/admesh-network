import { ArrowUpRight, CircleHelp, Sparkles } from "lucide-react";
import { Link } from "react-router-dom";
import { FeatureCard } from "../components/ui/feature-card";
import { PageHeading } from "../components/ui/page-heading";
import { featureCatalog } from "../features";

export function DashboardPage() {
  const nextFeatures = featureCatalog.filter((feature) => feature.state === "needs-api").slice(0, 4);
  return <>
    <PageHeading eyebrow="YOUR WORKSPACE" title="Good work starts here." description="A clear view of campaigns, publisher inventory, and platform activity will live in this workspace." action={<Link className="button button-primary" to="/campaigns">Explore campaigns <ArrowUpRight size={16} /></Link>} />
    <section className="welcome-panel"><div className="welcome-icon"><Sparkles size={20} /></div><div><p className="panel-kicker">PRODUCT FOUNDATION</p><h2>Your ad network workspace is taking shape.</h2><p>These product areas are ready to connect as their backend APIs are implemented.</p></div><Link className="panel-link" to="/settings">Review setup <ArrowUpRight size={15} /></Link></section>
    <div className="section-heading"><div><p className="eyebrow">START EXPLORING</p><h2>Workspace areas</h2></div><span className="muted-label"><CircleHelp size={15} /> Feature routes are foundations</span></div>
    <div className="feature-grid">{nextFeatures.map((feature) => <FeatureCard key={feature.id} feature={feature} />)}</div>
    <section className="notice"><span className="notice-mark">i</span><p>Live account data will appear when the related backend routes are ready. No performance or finance figures are mocked.</p></section>
  </>;
}
