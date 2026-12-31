import { Eye, Globe, Pencil, PlusCircle, Search, Trash2 } from "lucide-react";
import { useMemo, useState, type FormEvent } from "react";
import { Link } from "react-router-dom";
import { PageHeading } from "../../components/ui/page-heading";
import { PUBLISHER_ENDPOINTS } from "../api";
import { BackendStatusBanner } from "../components/backend-status-banner";
import { ConfirmModal } from "../components/confirm-modal";
import { IntegrationBadge, VerificationBadge } from "../components/status-badge";
import { usePublisherStore } from "../store";
import type { PublisherWebsite, VerificationStatus, WebsiteCategory } from "../types";

const CATEGORIES: WebsiteCategory[] = [
  "Technology & Software",
  "News & Media",
  "Finance & Business",
  "Gaming & Esports",
  "Education",
  "E-Commerce & Lifestyle",
  "Developer Tools",
];

export function PublisherWebsitesPage() {
  const { websites, placements, updateWebsite, removeWebsite } = usePublisherStore();
  const [search, setSearch] = useState("");
  const [categoryFilter, setCategoryFilter] = useState<string>("all");
  const [statusFilter, setStatusFilter] = useState<VerificationStatus | "all">("all");
  const [selectedSite, setSelectedSite] = useState<PublisherWebsite | null>(null);
  const [editingSite, setEditingSite] = useState<PublisherWebsite | null>(null);
  const [deletingSite, setDeletingSite] = useState<PublisherWebsite | null>(null);
  const [actionError, setActionError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const [editName, setEditName] = useState("");
  const [editDomain, setEditDomain] = useState("");
  const [editCategory, setEditCategory] = useState<WebsiteCategory>("Technology & Software");
  const [editDescription, setEditDescription] = useState("");
  const [editCountry, setEditCountry] = useState("");
  const [editLanguage, setEditLanguage] = useState("");

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return websites.filter((site) => {
      const matchesQ =
        !q ||
        site.name.toLowerCase().includes(q) ||
        site.domain.toLowerCase().includes(q) ||
        site.category.toLowerCase().includes(q);
      const matchesCat = categoryFilter === "all" || site.category === categoryFilter;
      const matchesStatus = statusFilter === "all" || site.verificationStatus === statusFilter;
      return matchesQ && matchesCat && matchesStatus;
    });
  }, [websites, search, categoryFilter, statusFilter]);

  function startEdit(site: PublisherWebsite) {
    setSelectedSite(null);
    setActionError(null);
    setEditingSite(site);
    setEditName(site.name);
    setEditDomain(site.domain);
    setEditCategory(site.category);
    setEditDescription(site.description);
    setEditCountry(site.country);
    setEditLanguage(site.language);
  }

  async function handleSaveEdit(e: FormEvent) {
    e.preventDefault();
    if (!editingSite || !editName.trim() || !editDomain.trim()) return;
    setActionError(null);
    setSaving(true);
    try {
      await updateWebsite(editingSite.id, {
        name: editName,
        domain: editDomain,
        category: editCategory,
        description: editDescription,
        country: editCountry,
        language: editLanguage,
      });
      setEditingSite(null);
    } catch (err) {
      setActionError(err instanceof Error ? err.message : "Failed to update website.");
    } finally {
      setSaving(false);
    }
  }

  return (
    <>
      <PageHeading
        eyebrow="WEBSITE MANAGEMENT"
        title="My Websites"
        description="Search, filter, inspect, edit, or remove your registered publisher properties."
        action={
          <Link className="button button-primary" to="/publisher/websites/new">
            <PlusCircle size={15} />
            Add Website
          </Link>
        }
      />

      <BackendStatusBanner
        endpoint={PUBLISHER_ENDPOINTS.websites}
        queryKeySuffix="my-websites"
      />

      {actionError && (
        <div className="pub-banner danger">
          <span>{actionError}</span>
        </div>
      )}

      <div className="pub-toolbar">
        <div className="pub-toolbar-group" style={{ flex: 1 }}>
          <div style={{ position: "relative", minWidth: 230, flex: "1 1 260px", maxWidth: 360 }}>
            <Search
              size={14}
              style={{ position: "absolute", left: 11, top: "50%", transform: "translateY(-50%)", color: "#94a3b8" }}
            />
            <input
              type="search"
              className="pub-input"
              style={{ paddingLeft: 32 }}
              placeholder="Search by website name or domain..."
              aria-label="Search websites"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
            />
          </div>

          <select
            className="pub-select"
            style={{ width: "auto", minWidth: 180 }}
            aria-label="Filter by category"
            value={categoryFilter}
            onChange={(e) => setCategoryFilter(e.target.value)}
          >
            <option value="all">All categories</option>
            {CATEGORIES.map((cat) => (
              <option key={cat} value={cat}>
                {cat}
              </option>
            ))}
          </select>

          <select
            className="pub-select"
            style={{ width: "auto", minWidth: 160 }}
            aria-label="Filter by verification status"
            value={statusFilter}
            onChange={(e) => setStatusFilter(e.target.value as VerificationStatus | "all")}
          >
            <option value="all">All domain states</option>
            <option value="pending">Pending</option>
            <option value="verified">Verified</option>
            <option value="failed">Failed</option>
            <option value="expired">Expired</option>
          </select>
        </div>
      </div>

      {filtered.length === 0 ? (
        <div className="pub-empty">
          <Globe size={28} style={{ color: "#64748b" }} />
          <h3>No matching websites found</h3>
          <p>
            {websites.length === 0
              ? "Register your first website to configure domain verification and ad placements."
              : "Adjust your search or filter criteria, or add a new website."}
          </p>
          <Link className="button button-primary" to="/publisher/websites/new">
            <PlusCircle size={15} />
            Add Website
          </Link>
        </div>
      ) : (
        <div className="pub-table-wrap">
          <table className="pub-table">
            <thead>
              <tr>
                <th>Website &amp; Domain</th>
                <th>Category</th>
                <th>Region / Language</th>
                <th>Domain Status</th>
                <th>Integration</th>
                <th>Placements</th>
                <th>Actions</th>
              </tr>
            </thead>
            <tbody>
              {filtered.map((site) => {
                const plcCount = placements.filter((p) => p.websiteId === site.id).length;
                return (
                  <tr key={site.id}>
                    <td>
                      <strong>{site.name}</strong>
                      <div className="pub-hint">{site.domain}</div>
                    </td>
                    <td>{site.category}</td>
                    <td>
                      <div>{site.country || "—"}</div>
                      <div className="pub-hint">{site.language}</div>
                    </td>
                    <td>
                      <VerificationBadge status={site.verificationStatus} />
                    </td>
                    <td>
                      <IntegrationBadge status={site.integrationStatus} />
                    </td>
                    <td>{plcCount}</td>
                    <td>
                      <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                        <button
                          type="button"
                          className="button button-secondary button-sm"
                          onClick={() => {
                            setEditingSite(null);
                            setSelectedSite(site);
                          }}
                        >
                          <Eye size={12} />
                          Details
                        </button>
                        <button
                          type="button"
                          className="button button-secondary button-sm"
                          onClick={() => startEdit(site)}
                        >
                          <Pencil size={12} />
                          Edit
                        </button>
                        <button
                          type="button"
                          className="button button-danger button-sm"
                          onClick={() => setDeletingSite(site)}
                        >
                          <Trash2 size={12} />
                          Remove
                        </button>
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}

      {selectedSite && (
        <section className="pub-card" style={{ marginTop: 20 }}>
          <div className="pub-card-header">
            <div>
              <h2 className="pub-card-title">{selectedSite.name} — Details</h2>
              <p className="pub-card-sub">
                Website ID: <code>{selectedSite.id}</code> • Publisher ID: <code>{selectedSite.publisherId}</code> • Config v{selectedSite.configVersion}
              </p>
            </div>
            <button
              type="button"
              className="button button-secondary button-sm"
              onClick={() => setSelectedSite(null)}
            >
              Close
            </button>
          </div>
          <div className="pub-grid-3" style={{ marginBottom: 14 }}>
            <div>
              <div className="pub-stat-label">CANONICAL URL</div>
              <div style={{ marginTop: 4, fontWeight: 600 }}>{selectedSite.canonicalUrl ?? `https://${selectedSite.domain}`}</div>
            </div>
            <div>
              <div className="pub-stat-label">CATEGORY</div>
              <div style={{ marginTop: 4 }}>{selectedSite.category}</div>
            </div>
            <div>
              <div className="pub-stat-label">COUNTRY / LANGUAGE</div>
              <div style={{ marginTop: 4 }}>
                {selectedSite.country || "—"} • {selectedSite.language}
              </div>
            </div>
          </div>
          <p className="pub-hint" style={{ fontSize: 13, color: "#334155", marginBottom: 14 }}>
            {selectedSite.description || "No description provided."}
          </p>
          <div style={{ display: "flex", gap: 10, flexWrap: "wrap" }}>
            <Link className="button button-primary button-sm" to="/publisher/verification">
              Verify Domain
            </Link>
            <Link className="button button-secondary button-sm" to="/publisher/integrations">
              Open Integration Workspace
            </Link>
            <Link className="button button-secondary button-sm" to="/publisher/placements">
              Manage Placements
            </Link>
          </div>
        </section>
      )}

      {editingSite && (
        <section className="pub-card" style={{ marginTop: 20 }}>
          <div className="pub-card-header">
            <div>
              <h2 className="pub-card-title">Edit Website: {editingSite.name}</h2>
              <p className="pub-card-sub">Changes save directly to the Rust backend.</p>
            </div>
          </div>
          <form onSubmit={(e) => void handleSaveEdit(e)} className="pub-form-grid">
            <div className="pub-field">
              <label className="pub-label" htmlFor="edit-site-name">Website Name</label>
              <input
                id="edit-site-name"
                className="pub-input"
                required
                value={editName}
                onChange={(e) => setEditName(e.target.value)}
              />
            </div>
            <div className="pub-field">
              <label className="pub-label" htmlFor="edit-site-domain">Domain</label>
              <input
                id="edit-site-domain"
                className="pub-input"
                required
                value={editDomain}
                onChange={(e) => setEditDomain(e.target.value)}
              />
            </div>
            <div className="pub-field">
              <label className="pub-label" htmlFor="edit-site-category">Category</label>
              <select
                id="edit-site-category"
                className="pub-select"
                value={editCategory}
                onChange={(e) => setEditCategory(e.target.value as WebsiteCategory)}
              >
                {CATEGORIES.map((c) => (
                  <option key={c} value={c}>{c}</option>
                ))}
              </select>
            </div>
            <div className="pub-field">
              <label className="pub-label" htmlFor="edit-site-country">Country</label>
              <input
                id="edit-site-country"
                className="pub-input"
                value={editCountry}
                onChange={(e) => setEditCountry(e.target.value)}
              />
            </div>
            <div className="pub-field">
              <label className="pub-label" htmlFor="edit-site-language">Language</label>
              <input
                id="edit-site-language"
                className="pub-input"
                value={editLanguage}
                onChange={(e) => setEditLanguage(e.target.value)}
              />
            </div>
            <div className="pub-field full">
              <label className="pub-label" htmlFor="edit-site-desc">Description</label>
              <textarea
                id="edit-site-desc"
                className="pub-textarea"
                value={editDescription}
                onChange={(e) => setEditDescription(e.target.value)}
              />
            </div>
            <div className="pub-field full" style={{ flexDirection: "row", gap: 10 }}>
              <button type="submit" className="button button-primary" disabled={saving}>
                {saving ? "Saving..." : "Save Changes"}
              </button>
              <button type="button" className="button button-secondary" onClick={() => setEditingSite(null)}>
                Cancel
              </button>
            </div>
          </form>
        </section>
      )}

      <ConfirmModal
        open={Boolean(deletingSite)}
        title="Remove website?"
        description={
          deletingSite
            ? `Removing "${deletingSite.name}" (${deletingSite.domain}) deletes its website record, verification challenges, and placements on the backend.`
            : ""
        }
        confirmLabel="Remove Website"
        danger
        onCancel={() => setDeletingSite(null)}
        onConfirm={() => {
          const target = deletingSite;
          setDeletingSite(null);
          if (!target) return;
          void removeWebsite(target.id)
            .then(() => {
              if (selectedSite?.id === target.id) setSelectedSite(null);
              if (editingSite?.id === target.id) setEditingSite(null);
            })
            .catch((err) => {
              setActionError(err instanceof Error ? err.message : "Failed to remove website.");
            });
        }}
      />
    </>
  );
}
