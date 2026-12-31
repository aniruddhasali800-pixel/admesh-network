import { featureCatalog } from "../features";
import { FeatureCard } from "../components/ui/feature-card";
import { PageHeading } from "../components/ui/page-heading";

export function InventoryPage() {
  const items = featureCatalog.filter((item) => ["websites", "scanner", "games", "placements"].includes(item.id));
  return <><PageHeading eyebrow="PUBLISHER WORKSPACE" title="Inventory" description="Register websites and games, verify ownership, and prepare approved ad placements." /><div className="feature-grid">{items.map((item) => <FeatureCard key={item.id} feature={item} />)}</div></>;
}
