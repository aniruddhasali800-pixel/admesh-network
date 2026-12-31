import { useParams } from "react-router-dom";
import { featureModules } from "..";
import { PageHeading } from "../../components/ui/page-heading";

export function FeatureModulePage() {
  const { featureId } = useParams();
  const module = featureModules.find((item) => item.id === featureId);
  if (!module) return <section className="callout">This feature module is not listed.</section>;
  return <>
    <PageHeading eyebrow={module.group.toUpperCase()} title={module.title} description={module.summary} />
    <section className="module-panel">
      <span className="status-chip needs-api">Backend route scaffolded</span>
      <h2>Feature workspace</h2>
      <p>This feature owns its API adapters, types, pages, hooks, validation, and UI components. The backend route currently returns an explicit <code>501 not_implemented</code> response.</p>
      <div className="module-api"><span>API base path</span><code>{module.apiPath}</code></div>
      <p className="module-footnote">No account, campaign, traffic, or finance data is fabricated while the server feature is unavailable.</p>
    </section>
  </>;
}
