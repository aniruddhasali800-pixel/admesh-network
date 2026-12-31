import { Link } from "react-router-dom";
import type { ProductFeature } from "../../features";

const statusLabel = { "needs-api": "Waiting for API", planned: "Planned", later: "Later phase" } as const;
export function FeatureCard({ feature }: { feature: ProductFeature }) {
  const card = <><div className="feature-card-top"><span className="feature-glyph">{feature.title.slice(0, 1)}</span><span className={`status-chip ${feature.state}`}>{statusLabel[feature.state]}</span></div><h3>{feature.title}</h3><p>{feature.summary}</p><span className="feature-link">View area <span aria-hidden="true">↗</span></span></>;
  return feature.state === "later" ? <article className="feature-card muted-card">{card}</article> : <Link className="feature-card" to={`/features/${feature.id}`}>{card}</Link>;
}
