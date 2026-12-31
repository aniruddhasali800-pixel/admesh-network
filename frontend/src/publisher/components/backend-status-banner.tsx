import { CheckCircle2, RefreshCw } from "lucide-react";
import { useEndpointProbe } from "../api";

export function BackendStatusBanner({
  endpoint,
  queryKeySuffix,
  title = "Backend connection",
}: {
  endpoint: string;
  queryKeySuffix: string;
  title?: string;
}) {
  const probe = useEndpointProbe(endpoint, queryKeySuffix);

  if (probe.isLoading) {
    return (
      <div className="pub-banner">
        <span>Checking backend route <code>{endpoint}</code>...</span>
      </div>
    );
  }

  if (probe.data?.implemented) {
    return (
      <div className="pub-banner" style={{ borderColor: "#bbf7d0", background: "#f0fdf4", color: "#166534" }}>
        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <CheckCircle2 size={15} />
          <span>
            <strong>Connected to Rust backend:</strong> Live requests are served by <code>{endpoint}</code>.
          </span>
        </div>
        <button
          type="button"
          className="button button-secondary button-sm"
          onClick={() => void probe.refetch()}
        >
          <RefreshCw size={12} />
          Refresh
        </button>
      </div>
    );
  }

  const detail = probe.data?.reachable
    ? `Backend route ${endpoint} responded with HTTP ${probe.data.status} (${probe.data.code}). Interactive forms on this screen operate in preview mode until this route is implemented.`
    : `Backend API at ${endpoint} is unreachable (${probe.data?.message ?? "offline"}). Start the Rust API on port 8080 to persist changes.`;

  return (
    <div className="pub-banner warn">
      <div>
        <strong>{title}:</strong> {detail}
      </div>
      <button
        type="button"
        className="button button-secondary button-sm"
        onClick={() => void probe.refetch()}
      >
        <RefreshCw size={12} />
        Re-check
      </button>
    </div>
  );
}
