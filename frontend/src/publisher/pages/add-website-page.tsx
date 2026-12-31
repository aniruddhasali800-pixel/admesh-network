import { useState, type FormEvent } from "react";
import { Link, useNavigate } from "react-router-dom";
import { PageHeading } from "../../components/ui/page-heading";
import { PUBLISHER_ENDPOINTS } from "../api";
import { BackendStatusBanner } from "../components/backend-status-banner";
import { usePublisherStore } from "../store";
import type { WebsiteCategory } from "../types";

const CATEGORIES: WebsiteCategory[] = [
  "Technology & Software",
  "News & Media",
  "Finance & Business",
  "Gaming & Esports",
  "Education",
  "E-Commerce & Lifestyle",
  "Developer Tools",
];

const COUNTRIES = [
  "United States",
  "United Kingdom",
  "Canada",
  "Germany",
  "India",
  "Australia",
  "Japan",
  "Global",
];

const LANGUAGES = ["English", "Spanish", "German", "French", "Hindi", "Japanese", "Portuguese"];

export function PublisherAddWebsitePage() {
  const navigate = useNavigate();
  const { addWebsite } = usePublisherStore();

  const [name, setName] = useState("");
  const [domain, setDomain] = useState("");
  const [category, setCategory] = useState<WebsiteCategory>("Technology & Software");
  const [description, setDescription] = useState("");
  const [country, setCountry] = useState("United States");
  const [language, setLanguage] = useState("English");
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    const trimmedName = name.trim();
    if (!trimmedName) {
      setError("Please enter a website name.");
      return;
    }
    if (!domain.trim()) {
      setError("Please enter a domain name (for example, example.com).");
      return;
    }

    setError(null);
    setSubmitting(true);
    try {
      await addWebsite({
        name: trimmedName,
        domain: domain.trim(),
        category,
        description,
        country,
        language,
      });
      navigate("/publisher/websites");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to register website.");
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <>
      <PageHeading
        eyebrow="WEBSITE ONBOARDING"
        title="Add Website"
        description="Register a website property on the backend to generate domain verification challenges, config JSON, and ad placements."
        action={
          <Link className="button button-secondary" to="/publisher/websites">
            Back to My Websites
          </Link>
        }
      />

      <BackendStatusBanner
        endpoint={PUBLISHER_ENDPOINTS.websites}
        queryKeySuffix="add-website"
      />

      <section className="pub-card" style={{ maxWidth: 820 }}>
        <form onSubmit={(e) => void handleSubmit(e)} className="pub-form-grid">
          <div className="pub-field">
            <label className="pub-label" htmlFor="site-name">Website Name</label>
            <input
              id="site-name"
              className="pub-input"
              required
              placeholder="e.g. Northstar Tech Blog"
              value={name}
              onChange={(e) => setName(e.target.value)}
            />
          </div>

          <div className="pub-field">
            <label className="pub-label" htmlFor="site-domain">Primary Domain</label>
            <input
              id="site-domain"
              className="pub-input"
              required
              placeholder="e.g. blog.example.com"
              value={domain}
              onChange={(e) => setDomain(e.target.value)}
            />
            <p className="pub-hint">Validated and normalized on the Rust backend (rejects private/localhost URLs and duplicates).</p>
          </div>

          <div className="pub-field">
            <label className="pub-label" htmlFor="site-category">Website Category</label>
            <select
              id="site-category"
              className="pub-select"
              value={category}
              onChange={(e) => setCategory(e.target.value as WebsiteCategory)}
            >
              {CATEGORIES.map((c) => (
                <option key={c} value={c}>{c}</option>
              ))}
            </select>
          </div>

          <div className="pub-field">
            <label className="pub-label" htmlFor="site-country">Primary Country</label>
            <select
              id="site-country"
              className="pub-select"
              value={country}
              onChange={(e) => setCountry(e.target.value)}
            >
              {COUNTRIES.map((c) => (
                <option key={c} value={c}>{c}</option>
              ))}
            </select>
          </div>

          <div className="pub-field">
            <label className="pub-label" htmlFor="site-language">Primary Language</label>
            <select
              id="site-language"
              className="pub-select"
              value={language}
              onChange={(e) => setLanguage(e.target.value)}
            >
              {LANGUAGES.map((l) => (
                <option key={l} value={l}>{l}</option>
              ))}
            </select>
          </div>

          <div className="pub-field full">
            <label className="pub-label" htmlFor="site-desc">Description</label>
            <textarea
              id="site-desc"
              className="pub-textarea"
              placeholder="Briefly describe your audience, content topics, and ad slot placement strategy..."
              value={description}
              onChange={(e) => setDescription(e.target.value)}
            />
          </div>

          {error && (
            <div className="pub-field full">
              <p className="pub-error">{error}</p>
            </div>
          )}

          <div className="pub-field full" style={{ flexDirection: "row", gap: 10 }}>
            <button type="submit" className="button button-primary" disabled={submitting}>
              {submitting ? "Registering..." : "Register Website"}
            </button>
            <Link className="button button-secondary" to="/publisher/websites">
              Cancel
            </Link>
          </div>
        </form>
      </section>
    </>
  );
}
