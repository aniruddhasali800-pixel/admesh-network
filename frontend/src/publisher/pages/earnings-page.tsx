import { CircleDollarSign, FileText } from "lucide-react";
import { Link } from "react-router-dom";
import { PageHeading } from "../../components/ui/page-heading";
import { PUBLISHER_ENDPOINTS } from "../api";
import { BackendStatusBanner } from "../components/backend-status-banner";

export function PublisherEarningsPage() {
  return (
    <>
      <PageHeading
        eyebrow="PUBLISHER FINANCE"
        title="Earnings & Invoices"
        description="View verified publisher revenue, available payout balance, pending earnings, and downloadable statements once connected to the ledger."
        action={
          <Link className="button button-secondary" to="/publisher/payouts">
            Configure Payouts
          </Link>
        }
      />

      <BackendStatusBanner
        endpoint={PUBLISHER_ENDPOINTS.earnings}
        queryKeySuffix="publisher-earnings"
      />

      <div className="finance-banner">
        <div className="finance-mark">$</div>
        <div>
          <strong>Ledger-backed balances only.</strong>
          <p>
            This frontend never invents available balances, pending earnings, or invoices when the backend ledger API is unavailable.
          </p>
        </div>
      </div>

      <div className="pub-grid-3" style={{ marginBottom: 22 }}>
        <div className="pub-stat-card">
          <div className="pub-stat-label">AVAILABLE BALANCE</div>
          <div className="pub-stat-value">--</div>
          <div className="pub-stat-meta">Waiting for /api/v1/earnings</div>
        </div>
        <div className="pub-stat-card">
          <div className="pub-stat-label">PENDING EARNINGS</div>
          <div className="pub-stat-value">--</div>
          <div className="pub-stat-meta">Subject to traffic validation</div>
        </div>
        <div className="pub-stat-card">
          <div className="pub-stat-label">LAST SETTLED PERIOD</div>
          <div className="pub-stat-value">--</div>
          <div className="pub-stat-meta">No statements issued yet</div>
        </div>
      </div>

      <div className="pub-grid-2">
        <section className="pub-card">
          <div className="pub-card-header">
            <div>
              <h2 className="pub-card-title">Earnings Overview</h2>
              <p className="pub-card-sub">Monthly revenue breakdown by verified website.</p>
            </div>
          </div>
          <div className="pub-empty">
            <CircleDollarSign size={26} />
            <h3>No earnings records yet</h3>
            <p>
              Validated publisher earnings will appear here once ad delivery and ledger settlement endpoints are implemented.
            </p>
          </div>
        </section>

        <section className="pub-card">
          <div className="pub-card-header">
            <div>
              <h2 className="pub-card-title">Publisher Invoices &amp; Statements</h2>
              <p className="pub-card-sub">Generated monthly after settlement.</p>
            </div>
          </div>
          <div className="pub-empty">
            <FileText size={26} />
            <h3>No invoices generated</h3>
            <p>
              Self-billing statements and credit notes will be downloadable here when <code>/api/v1/invoices</code> is live.
            </p>
          </div>
        </section>
      </div>
    </>
  );
}
