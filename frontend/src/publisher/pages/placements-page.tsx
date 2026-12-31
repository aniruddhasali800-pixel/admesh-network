import { LayoutGrid, Pencil, PlusCircle, Trash2 } from "lucide-react";
import { useState, type FormEvent } from "react";
import { Link } from "react-router-dom";
import { PageHeading } from "../../components/ui/page-heading";
import { PUBLISHER_ENDPOINTS } from "../api";
import { BackendStatusBanner } from "../components/backend-status-banner";
import { CodeBlock } from "../components/code-block";
import { ConfirmModal } from "../components/confirm-modal";
import { PlacementBadge } from "../components/status-badge";
import { usePublisherStore } from "../store";
import type { AdFormat, AdPlacement, PlacementStatus } from "../types";

const FORMAT_OPTIONS: { value: AdFormat; label: string; w: number | "auto"; h: number | "auto" }[] = [
  { value: "banner", label: "Banner ads (e.g. 728x90 / 320x50)", w: 728, h: 90 },
  { value: "native", label: "Native ads (e.g. 300x250 card)", w: 300, h: 250 },
  { value: "video", label: "Video ads (16:9 player)", w: 640, h: 360 },
  { value: "in_feed", label: "In-feed ads (fluid stream unit)", w: 468, h: 120 },
  { value: "responsive", label: "Responsive ads (auto fluid)", w: "auto", h: "auto" },
];

export function PublisherPlacementsPage() {
  const { websites, placements, addPlacement, updatePlacement, removePlacement } =
    usePublisherStore();

  const [websiteId, setWebsiteId] = useState<string>(websites[0]?.id ?? "");
  const [name, setName] = useState("");
  const [format, setFormat] = useState<AdFormat>("banner");
  const [widthInput, setWidthInput] = useState<string>("728");
  const [heightInput, setHeightInput] = useState<string>("90");
  const [responsive, setResponsive] = useState<boolean>(true);
  const [editing, setEditing] = useState<AdPlacement | null>(null);
  const [previewPlc, setPreviewPlc] = useState<AdPlacement | null>(placements[0] ?? null);
  const [deleting, setDeleting] = useState<AdPlacement | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const selectedWebsiteId = websites.some((w) => w.id === websiteId)
    ? websiteId
    : (websites[0]?.id ?? "");

  function handleFormatChange(nextFormat: AdFormat) {
    setFormat(nextFormat);
    const preset = FORMAT_OPTIONS.find((f) => f.value === nextFormat);
    if (preset) {
      setWidthInput(String(preset.w));
      setHeightInput(String(preset.h));
      setResponsive(nextFormat === "responsive" || nextFormat === "in_feed");
    }
  }

  function parseDimension(raw: string): number | "auto" {
    if (raw.trim().toLowerCase() === "auto") return "auto";
    const num = Number(raw);
    return Number.isFinite(num) && num > 0 ? Math.round(num) : "auto";
  }

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    if (!selectedWebsiteId) {
      setError("Add a website before creating placements.");
      return;
    }
    if (!name.trim()) {
      setError("Enter a placement name.");
      return;
    }
    setError(null);
    setSubmitting(true);
    const width = parseDimension(widthInput);
    const height = parseDimension(heightInput);

    try {
      if (editing) {
        await updatePlacement(editing.id, {
          name: name.trim(),
          format,
          width,
          height,
          responsive,
        });
        setPreviewPlc({
          ...editing,
          name: name.trim(),
          format,
          width,
          height,
          responsive,
        });
        setEditing(null);
      } else {
        const created = await addPlacement({
          websiteId: selectedWebsiteId,
          name,
          format,
          width,
          height,
          responsive,
        });
        setPreviewPlc(created);
      }
      setName("");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to save placement.");
    } finally {
      setSubmitting(false);
    }
  }

  function beginEdit(plc: AdPlacement) {
    setEditing(plc);
    setWebsiteId(plc.websiteId);
    setName(plc.name);
    setFormat(plc.format);
    setWidthInput(String(plc.width));
    setHeightInput(String(plc.height));
    setResponsive(plc.responsive);
    setPreviewPlc(plc);
    setError(null);
  }

  const activePreview = previewPlc ?? placements[0] ?? null;
  const activeSite = activePreview
    ? websites.find((w) => w.id === activePreview.websiteId)
    : null;

  const previewWidth =
    activePreview?.width === "auto"
      ? "100%"
      : `${Math.min(Number(activePreview?.width ?? 320), 480)}px`;
  const previewHeight =
    activePreview?.height === "auto"
      ? "110px"
      : `${Math.min(Math.max(Number(activePreview?.height ?? 100), 76), 190)}px`;

  return (
    <>
      <PageHeading
        eyebrow="AD INVENTORY"
        title="Ad Placements"
        description="Configure banner, native, video, in-feed, and responsive ad placements for your registered websites."
      />

      <BackendStatusBanner
        endpoint={PUBLISHER_ENDPOINTS.placements}
        queryKeySuffix="ad-placements"
      />

      {websites.length === 0 ? (
        <div className="pub-empty">
          <LayoutGrid size={28} />
          <h3>No websites available</h3>
          <p>Register a website first before creating ad placements.</p>
          <Link className="button button-primary" to="/publisher/websites/new">
            Add Website
          </Link>
        </div>
      ) : (
        <>
          <div className="pub-grid-2" style={{ marginBottom: 22 }}>
            <section className="pub-card">
              <div className="pub-card-header">
                <div>
                  <h2 className="pub-card-title">
                    {editing ? `Edit Placement: ${editing.name}` : "Create Ad Placement"}
                  </h2>
                  <p className="pub-card-sub">
                    Validated on the Rust backend (dimensions 50–4096 px or responsive auto).
                  </p>
                </div>
              </div>

              <form onSubmit={(e) => void handleSubmit(e)} className="pub-form-grid">
                <div className="pub-field">
                  <label className="pub-label" htmlFor="plc-website">Website</label>
                  <select
                    id="plc-website"
                    className="pub-select"
                    disabled={Boolean(editing)}
                    value={selectedWebsiteId}
                    onChange={(e) => setWebsiteId(e.target.value)}
                  >
                    {websites.map((w) => (
                      <option key={w.id} value={w.id}>
                        {w.name} ({w.domain})
                      </option>
                    ))}
                  </select>
                </div>

                <div className="pub-field">
                  <label className="pub-label" htmlFor="plc-name">Placement Name</label>
                  <input
                    id="plc-name"
                    className="pub-input"
                    required
                    placeholder="e.g. Article Footer Native"
                    value={name}
                    onChange={(e) => setName(e.target.value)}
                  />
                </div>

                <div className="pub-field full">
                  <label className="pub-label" htmlFor="plc-format">Ad Format</label>
                  <select
                    id="plc-format"
                    className="pub-select"
                    value={format}
                    onChange={(e) => handleFormatChange(e.target.value as AdFormat)}
                  >
                    {FORMAT_OPTIONS.map((opt) => (
                      <option key={opt.value} value={opt.value}>
                        {opt.label}
                      </option>
                    ))}
                  </select>
                </div>

                <div className="pub-field">
                  <label className="pub-label" htmlFor="plc-width">Width (px or auto)</label>
                  <input
                    id="plc-width"
                    className="pub-input"
                    value={widthInput}
                    onChange={(e) => setWidthInput(e.target.value)}
                  />
                </div>

                <div className="pub-field">
                  <label className="pub-label" htmlFor="plc-height">Height (px or auto)</label>
                  <input
                    id="plc-height"
                    className="pub-input"
                    value={heightInput}
                    onChange={(e) => setHeightInput(e.target.value)}
                  />
                </div>

                <div className="pub-field full">
                  <label className="pub-check-item">
                    <input
                      type="checkbox"
                      checked={responsive}
                      onChange={(e) => setResponsive(e.target.checked)}
                    />
                    <span>Enable responsive container scaling on narrow viewports</span>
                  </label>
                </div>

                {error && (
                  <div className="pub-field full">
                    <p className="pub-error">{error}</p>
                  </div>
                )}

                <div className="pub-field full" style={{ flexDirection: "row", gap: 10 }}>
                  <button type="submit" className="button button-primary" disabled={submitting}>
                    <PlusCircle size={14} />
                    {submitting ? "Saving..." : editing ? "Save Placement" : "Create Placement"}
                  </button>
                  {editing && (
                    <button
                      type="button"
                      className="button button-secondary"
                      onClick={() => {
                        setEditing(null);
                        setName("");
                      }}
                    >
                      Cancel
                    </button>
                  )}
                </div>
              </form>
            </section>

            <section className="pub-card">
              <div className="pub-card-header">
                <div>
                  <h2 className="pub-card-title">Placement Preview &amp; Snippet</h2>
                  <p className="pub-card-sub">
                    {activePreview
                      ? `${activePreview.name} (${activePreview.format})`
                      : "Select or create a placement to preview its container."}
                  </p>
                </div>
                {activePreview && <PlacementBadge status={activePreview.status} />}
              </div>

              {activePreview ? (
                <div style={{ display: "grid", gap: 14 }}>
                  <div className="pub-preview-stage">
                    <div
                      className="pub-preview-box"
                      style={{ width: previewWidth, minHeight: previewHeight }}
                    >
                      <div style={{ display: "flex", justifyContent: "space-between", fontSize: 11, color: "#64748b" }}>
                        <span>{activePreview.format.toUpperCase()} SLOT PREVIEW</span>
                        <span>
                          {activePreview.width} × {activePreview.height}
                          {activePreview.responsive ? " • responsive" : ""}
                        </span>
                      </div>
                      <div style={{ fontWeight: 700, fontSize: 14, color: "#172336" }}>
                        {activePreview.name}
                      </div>
                      <div style={{ fontSize: 11, color: "#64748b" }}>
                        Placeholder container — live creatives load once ad delivery is implemented.
                      </div>
                    </div>
                  </div>

                  <CodeBlock
                    title="Placement Installation Code"
                    code={`<div\n  data-northstar-placement="${activePreview.id}"\n  data-website-id="${activePreview.websiteId}"\n  data-publisher-id="${activeSite?.publisherId ?? ""}"\n  data-format="${activePreview.format}"\n  data-responsive="${String(activePreview.responsive)}"\n  style="max-width: ${activePreview.width === "auto" ? "100%" : `${activePreview.width}px`}; min-height: ${activePreview.height === "auto" ? "120px" : `${activePreview.height}px`};"\n></div>`}
                  />
                </div>
              ) : (
                <div className="pub-empty">
                  <p>No placement selected yet.</p>
                </div>
              )}
            </section>
          </div>

          <div className="pub-table-wrap">
            <table className="pub-table">
              <thead>
                <tr>
                  <th>Placement</th>
                  <th>Website</th>
                  <th>Format</th>
                  <th>Dimensions</th>
                  <th>Status</th>
                  <th>Actions</th>
                </tr>
              </thead>
              <tbody>
                {placements.map((plc) => {
                  const site = websites.find((w) => w.id === plc.websiteId);
                  return (
                    <tr key={plc.id}>
                      <td>
                        <strong>{plc.name}</strong>
                        <div className="pub-hint"><code>{plc.id}</code></div>
                      </td>
                      <td>{site ? site.name : plc.websiteId}</td>
                      <td style={{ textTransform: "capitalize" }}>{plc.format.replace("_", "-")}</td>
                      <td>
                        {plc.width} × {plc.height}
                        {plc.responsive ? " (responsive)" : ""}
                      </td>
                      <td>
                        <select
                          aria-label={`Status for ${plc.name}`}
                          className="pub-select"
                          style={{ width: "auto", padding: "5px 8px", fontSize: 12 }}
                          value={plc.status}
                          onChange={(e) => {
                            const nextStatus = e.target.value as PlacementStatus;
                            void updatePlacement(plc.id, { status: nextStatus }).catch((err) =>
                              setError(err instanceof Error ? err.message : "Status update failed.")
                            );
                          }}
                        >
                          <option value="enabled">Enabled</option>
                          <option value="disabled">Disabled</option>
                          <option value="pending_review">Pending review</option>
                        </select>
                      </td>
                      <td>
                        <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                          <button
                            type="button"
                            className="button button-secondary button-sm"
                            onClick={() => setPreviewPlc(plc)}
                          >
                            Preview
                          </button>
                          <button
                            type="button"
                            className="button button-secondary button-sm"
                            onClick={() => beginEdit(plc)}
                          >
                            <Pencil size={12} />
                            Edit
                          </button>
                          <button
                            type="button"
                            className="button button-danger button-sm"
                            onClick={() => setDeleting(plc)}
                          >
                            <Trash2 size={12} />
                            Delete
                          </button>
                        </div>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        </>
      )}

      <ConfirmModal
        open={Boolean(deleting)}
        title="Delete placement?"
        description={
          deleting
            ? `Remove "${deleting.name}" (${deleting.id}) from the backend?`
            : ""
        }
        confirmLabel="Delete Placement"
        danger
        onCancel={() => setDeleting(null)}
        onConfirm={() => {
          const target = deleting;
          setDeleting(null);
          if (!target) return;
          void removePlacement(target.id)
            .then(() => {
              if (previewPlc?.id === target.id) setPreviewPlc(null);
              if (editing?.id === target.id) setEditing(null);
            })
            .catch((err) => {
              setError(err instanceof Error ? err.message : "Failed to delete placement.");
            });
        }}
      />
    </>
  );
}
