import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Film, Pause, Play, Plus, Trash2, Upload } from "lucide-react";
import { type FormEvent, useEffect, useState } from "react";
import { featureCatalog } from "../features";
import { FeatureCard } from "../components/ui/feature-card";
import { PageHeading } from "../components/ui/page-heading";
import { adsApi, adVideoSrc, type BusinessAd } from "../lib/ads-api";

const MAX_VIDEO_BYTES = 25 * 1024 * 1024;
const ALLOWED_MIME_TYPES = ["video/mp4", "video/webm", "video/quicktime"];

function formatBytes(bytes: number | null): string {
  if (!bytes || bytes <= 0) return "—";
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function CampaignsPage() {
  const queryClient = useQueryClient();
  const [demoToken, setDemoToken] = useState(() => sessionStorage.getItem("admesh_demo_token"));
  const [loginEmail, setLoginEmail] = useState("");
  const [loginPassword, setLoginPassword] = useState("");
  const [loginError, setLoginError] = useState<string | null>(null);
  const [loginBusy, setLoginBusy] = useState(false);
  const [showForm, setShowForm] = useState(true);
  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [destinationUrl, setDestinationUrl] = useState("https://");
  const [videoFile, setVideoFile] = useState<File | null>(null);
  const [previewUrl, setPreviewUrl] = useState<string | null>(null);
  const [formError, setFormError] = useState<string | null>(null);
  const [successMessage, setSuccessMessage] = useState<string | null>(null);

  const adsQuery = useQuery({
    queryKey: ["business-ads"],
    queryFn: () => adsApi.listAds(demoToken ?? undefined),
    enabled: !import.meta.env.PROD || Boolean(demoToken),
    retry: false,
  });

  useEffect(() => {
    if (!videoFile) {
      setPreviewUrl(null);
      return;
    }
    const url = URL.createObjectURL(videoFile);
    setPreviewUrl(url);
    return () => URL.revokeObjectURL(url);
  }, [videoFile]);

  const createAndUpload = useMutation({
    mutationFn: async () => {
      const created = await adsApi.createAd({
        title: title.trim(),
        description: description.trim(),
        destination_url: destinationUrl.trim(),
      }, demoToken ?? undefined);
      if (!videoFile) return created;
      return adsApi.uploadVideo(created.id, videoFile, demoToken ?? undefined);
    },
    onSuccess: (ad) => {
      queryClient.invalidateQueries({ queryKey: ["business-ads"] });
      setTitle("");
      setDescription("");
      setDestinationUrl("https://");
      setVideoFile(null);
      setFormError(null);
      setSuccessMessage(
        ad.has_video
          ? `Ad "${ad.title}" created and video uploaded.`
          : `Draft ad "${ad.title}" created.`,
      );
    },
    onError: (err) => {
      setSuccessMessage(null);
      setFormError(err instanceof Error ? err.message : "Failed to save ad.");
    },
  });

  const toggleStatus = useMutation({
    mutationFn: (ad: BusinessAd) =>
      adsApi.updateStatus(ad.id, ad.status === "active" ? "paused" : "active", demoToken ?? undefined),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ["business-ads"] }),
    onError: (err) => setFormError(err instanceof Error ? err.message : "Failed to update status."),
  });

  const removeAd = useMutation({
    mutationFn: (id: string) => adsApi.deleteAd(id, demoToken ?? undefined),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ["business-ads"] }),
    onError: (err) => setFormError(err instanceof Error ? err.message : "Failed to delete ad."),
  });

  const handleFileChange = (file: File | null) => {
    setFormError(null);
    if (!file) {
      setVideoFile(null);
      return;
    }
    if (file.type && !ALLOWED_MIME_TYPES.includes(file.type)) {
      setFormError("Only MP4, WebM, or MOV video files are allowed.");
      return;
    }
    if (file.size > MAX_VIDEO_BYTES) {
      setFormError("Video file must be 25 MB or smaller.");
      return;
    }
    setVideoFile(file);
  };

  const handleSubmit = (event: FormEvent) => {
    event.preventDefault();
    setFormError(null);
    setSuccessMessage(null);
    if (!title.trim()) {
      setFormError("Please enter an ad title.");
      return;
    }
    if (!destinationUrl.trim().startsWith("http")) {
      setFormError("Destination URL must start with https:// or http://.");
      return;
    }
    if (!videoFile) {
      setFormError("Please choose an ad video file (MP4, WebM, or MOV).");
      return;
    }
    createAndUpload.mutate();
  };

  const items = featureCatalog.filter((item) =>
    ["campaigns", "creatives", "targeting", "wallets"].includes(item.id),
  );
  const ads = adsQuery.data ?? [];

  const signInToDemo = async (event: FormEvent) => {
    event.preventDefault();
    setLoginBusy(true);
    setLoginError(null);
    try {
      const session = await adsApi.demoLogin(loginEmail.trim(), loginPassword);
      sessionStorage.setItem("admesh_demo_token", session.token);
      setDemoToken(session.token);
      setLoginPassword("");
      await queryClient.invalidateQueries({ queryKey: ["business-ads"] });
    } catch (err) {
      setLoginError(err instanceof Error ? err.message : "Demo sign-in failed.");
    } finally {
      setLoginBusy(false);
    }
  };

  const signOutDemo = () => {
    sessionStorage.removeItem("admesh_demo_token");
    setDemoToken(null);
    queryClient.removeQueries({ queryKey: ["business-ads"] });
  };

  return (
    <>
      <PageHeading
        eyebrow="BUSINESS / ADVERTISER WORKSPACE"
        title="Video Ads"
        description="Add a new ad and upload your promotional video (MP4, WebM, or MOV, max 25 MB). Website owners cannot upload ads."
        action={
          <button
            className="button button-primary"
            type="button"
            onClick={() => setShowForm((v) => !v)}
          >
            <Plus size={16} /> {showForm ? "Hide form" : "New video ad"}
          </button>
        }
      />

      {import.meta.env.PROD && (
        <form onSubmit={demoToken ? (event) => { event.preventDefault(); signOutDemo(); } : signInToDemo}
          className="callout" style={{ display: "flex", flexWrap: "wrap", alignItems: "end", gap: "0.75rem", marginBottom: "1rem" }}>
          {demoToken ? (
            <>
              <span style={{ flex: 1 }}>Demo session is active for this browser tab.</span>
              <button className="button" type="submit">Sign out of demo</button>
            </>
          ) : (
            <>
              <label style={{ display: "grid", gap: "0.35rem", fontSize: "0.875rem" }}>
                <span>Demo email</span>
                <input type="email" autoComplete="username" value={loginEmail} onChange={(e) => setLoginEmail(e.target.value)} required />
              </label>
              <label style={{ display: "grid", gap: "0.35rem", fontSize: "0.875rem" }}>
                <span>Demo password</span>
                <input type="password" autoComplete="current-password" value={loginPassword} onChange={(e) => setLoginPassword(e.target.value)} required />
              </label>
              <button className="button button-primary" type="submit" disabled={loginBusy}>
                {loginBusy ? "Signing in…" : "Sign in to demo"}
              </button>
              {loginError && <div role="alert" style={{ flexBasis: "100%", color: "#b91c1c", fontSize: "0.875rem" }}>{loginError}</div>}
            </>
          )}
        </form>
      )}

      {showForm && (
        <form
          onSubmit={handleSubmit}
          className="callout"
          style={{ display: "grid", gap: "1rem", marginBottom: "1.5rem" }}
        >
          <div style={{ display: "flex", alignItems: "center", gap: "0.5rem" }}>
            <Upload size={18} />
            <strong>Create New Ad &amp; Upload Video</strong>
          </div>

          <div
            style={{
              display: "grid",
              gridTemplateColumns: "repeat(auto-fit, minmax(220px, 1fr))",
              gap: "0.875rem",
            }}
          >
            <label style={{ display: "grid", gap: "0.35rem", fontSize: "0.875rem" }}>
              <span>Ad Title *</span>
              <input
                type="text"
                value={title}
                onChange={(e) => setTitle(e.target.value)}
                placeholder="Summer Sale Promo"
                maxLength={120}
                required
                style={{
                  padding: "0.6rem 0.75rem",
                  borderRadius: "8px",
                  border: "1px solid #cbd5e1",
                  background: "#fff",
                }}
              />
            </label>

            <label style={{ display: "grid", gap: "0.35rem", fontSize: "0.875rem" }}>
              <span>Destination URL *</span>
              <input
                type="url"
                value={destinationUrl}
                onChange={(e) => setDestinationUrl(e.target.value)}
                placeholder="https://yourbusiness.com/offer"
                required
                style={{
                  padding: "0.6rem 0.75rem",
                  borderRadius: "8px",
                  border: "1px solid #cbd5e1",
                  background: "#fff",
                }}
              />
            </label>
          </div>

          <label style={{ display: "grid", gap: "0.35rem", fontSize: "0.875rem" }}>
            <span>Short Description (optional)</span>
            <input
              type="text"
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              placeholder="15-second launch video for our new product"
              maxLength={500}
              style={{
                padding: "0.6rem 0.75rem",
                borderRadius: "8px",
                border: "1px solid #cbd5e1",
                background: "#fff",
              }}
            />
          </label>

          <label style={{ display: "grid", gap: "0.35rem", fontSize: "0.875rem" }}>
            <span>Ad Video File * (MP4, WebM, MOV — max 25 MB)</span>
            <input
              type="file"
              accept="video/mp4,video/webm,video/quicktime"
              onChange={(e) => handleFileChange(e.target.files?.[0] ?? null)}
              required
              style={{
                padding: "0.5rem",
                borderRadius: "8px",
                border: "1px dashed #94a3b8",
                background: "#f8fafc",
              }}
            />
          </label>

          {previewUrl && (
            <video
              src={previewUrl}
              controls
              muted
              style={{
                width: "100%",
                maxWidth: "420px",
                borderRadius: "10px",
                border: "1px solid #e2e8f0",
                background: "#0f172a",
              }}
            />
          )}

          {formError && (
            <div style={{ color: "#b91c1c", fontSize: "0.875rem", fontWeight: 500 }}>
              {formError}
            </div>
          )}
          {successMessage && (
            <div style={{ color: "#15803d", fontSize: "0.875rem", fontWeight: 500 }}>
              {successMessage}
            </div>
          )}

          <div>
            <button
              className="button button-primary"
              type="submit"
              disabled={createAndUpload.isPending}
            >
              <Film size={16} />{" "}
              {createAndUpload.isPending ? "Uploading video..." : "Create ad & upload video"}
            </button>
          </div>
        </form>
      )}

      <div style={{ marginBottom: "2rem" }}>
        <h2 style={{ fontSize: "1.1rem", marginBottom: "0.75rem" }}>
          Your Uploaded Video Ads ({ads.length})
        </h2>

        {adsQuery.isLoading && <div className="callout">Loading ads from backend...</div>}
        {adsQuery.isError && (
          <div className="callout" style={{ color: "#b91c1c" }}>
            Could not load ads from backend:{" "}
            {adsQuery.error instanceof Error ? adsQuery.error.message : "Network error"}
          </div>
        )}
        {!adsQuery.isLoading && !adsQuery.isError && ads.length === 0 && (
          <div className="callout">No ads uploaded yet. Add your first video ad above.</div>
        )}

        <div
          style={{
            display: "grid",
            gridTemplateColumns: "repeat(auto-fill, minmax(300px, 1fr))",
            gap: "1rem",
          }}
        >
          {ads.map((ad) => {
            const src = adVideoSrc(ad.video_url);
            return (
              <div
                key={ad.id}
                style={{
                  border: "1px solid #e2e8f0",
                  borderRadius: "12px",
                  padding: "1rem",
                  background: "#fff",
                  display: "grid",
                  gap: "0.65rem",
                }}
              >
                <div
                  style={{
                    display: "flex",
                    justifyContent: "space-between",
                    alignItems: "center",
                    gap: "0.5rem",
                  }}
                >
                  <strong style={{ fontSize: "1rem" }}>{ad.title}</strong>
                  <span
                    style={{
                      fontSize: "0.75rem",
                      padding: "0.15rem 0.55rem",
                      borderRadius: "999px",
                      background: ad.status === "active" ? "#dcfce7" : "#f1f5f9",
                      color: ad.status === "active" ? "#166534" : "#334155",
                      textTransform: "uppercase",
                      fontWeight: 600,
                    }}
                  >
                    {ad.status}
                  </span>
                </div>

                {src && (
                  <video
                    src={src}
                    controls
                    preload="metadata"
                    style={{
                      width: "100%",
                      maxHeight: "200px",
                      borderRadius: "8px",
                      background: "#0f172a",
                    }}
                  />
                )}

                {ad.description && (
                  <p style={{ margin: 0, fontSize: "0.875rem", color: "#475569" }}>
                    {ad.description}
                  </p>
                )}

                <div style={{ fontSize: "0.8rem", color: "#64748b", display: "grid", gap: "0.2rem" }}>
                  <span>
                    File: {ad.video_original_name ?? "No video"} ({formatBytes(ad.video_size_bytes)})
                  </span>
                  <span>
                    Link:{" "}
                    <a href={ad.destination_url} target="_blank" rel="noreferrer">
                      {ad.destination_url}
                    </a>
                  </span>
                </div>

                <div style={{ display: "flex", gap: "0.5rem", marginTop: "0.25rem" }}>
                  <button
                    className="button"
                    type="button"
                    disabled={!ad.has_video || toggleStatus.isPending}
                    onClick={() => toggleStatus.mutate(ad)}
                  >
                    {ad.status === "active" ? <Pause size={14} /> : <Play size={14} />}{" "}
                    {ad.status === "active" ? "Pause" : "Activate"}
                  </button>
                  <button
                    className="button"
                    type="button"
                    disabled={removeAd.isPending}
                    onClick={() => removeAd.mutate(ad.id)}
                  >
                    <Trash2 size={14} /> Delete
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      </div>

      <div className="feature-grid">
        {items.map((item) => (
          <FeatureCard key={item.id} feature={item} />
        ))}
      </div>
    </>
  );
}
