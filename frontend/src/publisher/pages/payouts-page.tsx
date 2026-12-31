import { Landmark } from "lucide-react";
import { useState, type FormEvent } from "react";
import { PageHeading } from "../../components/ui/page-heading";
import { PUBLISHER_ENDPOINTS } from "../api";
import { BackendStatusBanner } from "../components/backend-status-banner";
import { usePublisherStore } from "../store";
import type { PayoutProfile } from "../types";

export function PublisherPayoutsPage() {
  const { payoutProfile, updatePayoutProfile } = usePublisherStore();

  const [accountHolder, setAccountHolder] = useState(payoutProfile.accountHolder);
  const [payoutMethod, setPayoutMethod] = useState<PayoutProfile["payoutMethod"]>(
    payoutProfile.payoutMethod
  );
  const [bankName, setBankName] = useState(payoutProfile.bankName);
  const [routingLast4, setRoutingLast4] = useState(payoutProfile.routingLast4);
  const [accountLast4, setAccountLast4] = useState(payoutProfile.accountLast4);
  const [currency, setCurrency] = useState(payoutProfile.currency);
  const [taxFormType, setTaxFormType] = useState<PayoutProfile["taxFormType"]>(
    payoutProfile.taxFormType
  );
  const [taxCountry, setTaxCountry] = useState(payoutProfile.taxCountry);
  const [taxIdLast4, setTaxIdLast4] = useState(payoutProfile.taxIdLast4);
  const [savedMsg, setSavedMsg] = useState<string | null>(null);

  function handleSave(e: FormEvent) {
    e.preventDefault();
    updatePayoutProfile({
      accountHolder,
      payoutMethod,
      bankName,
      routingLast4: routingLast4.slice(-4),
      accountLast4: accountLast4.slice(-4),
      currency,
      taxFormType,
      taxCountry,
      taxIdLast4: taxIdLast4.slice(-4),
    });
    setSavedMsg("Saved to local frontend preview (no banking data is transmitted or persisted on a server).");
  }

  return (
    <>
      <PageHeading
        eyebrow="PAYOUT CONFIGURATION"
        title="Payouts, Bank &amp; Tax Info"
        description="Configure payment destination details, tax documentation status, and inspect payout history."
      />

      <BackendStatusBanner
        endpoint={PUBLISHER_ENDPOINTS.payouts}
        queryKeySuffix="publisher-payouts"
      />

      <div className="pub-grid-2" style={{ marginBottom: 22 }}>
        <section className="pub-card">
          <div className="pub-card-header">
            <div>
              <h2 className="pub-card-title">Payment &amp; Bank Account Settings</h2>
              <p className="pub-card-sub">
                Only masked last-4 metadata is modeled in the UI. Full bank/routing submission belongs in a PCI/KYC-verified backend flow.
              </p>
            </div>
          </div>

          <form onSubmit={handleSave} className="pub-form-grid">
            <div className="pub-field">
              <label className="pub-label" htmlFor="pay-holder">Account Holder / Legal Name</label>
              <input
                id="pay-holder"
                className="pub-input"
                placeholder="e.g. Acme Media LLC"
                value={accountHolder}
                onChange={(e) => setAccountHolder(e.target.value)}
              />
            </div>

            <div className="pub-field">
              <label className="pub-label" htmlFor="pay-method">Payout Method</label>
              <select
                id="pay-method"
                className="pub-select"
                value={payoutMethod}
                onChange={(e) =>
                  setPayoutMethod(e.target.value as PayoutProfile["payoutMethod"])
                }
              >
                <option value="bank_transfer">Bank Transfer</option>
                <option value="ach">ACH (US)</option>
                <option value="wire">International Wire</option>
              </select>
            </div>

            <div className="pub-field">
              <label className="pub-label" htmlFor="pay-bank">Bank Name</label>
              <input
                id="pay-bank"
                className="pub-input"
                placeholder="e.g. First National Bank"
                value={bankName}
                onChange={(e) => setBankName(e.target.value)}
              />
            </div>

            <div className="pub-field">
              <label className="pub-label" htmlFor="pay-currency">Payout Currency</label>
              <select
                id="pay-currency"
                className="pub-select"
                value={currency}
                onChange={(e) => setCurrency(e.target.value)}
              >
                <option value="USD">USD ($)</option>
                <option value="EUR">EUR (€)</option>
                <option value="GBP">GBP (£)</option>
              </select>
            </div>

            <div className="pub-field">
              <label className="pub-label" htmlFor="pay-routing">Routing Last 4 (Preview)</label>
              <input
                id="pay-routing"
                className="pub-input"
                maxLength={4}
                placeholder="1234"
                value={routingLast4}
                onChange={(e) => setRoutingLast4(e.target.value)}
              />
            </div>

            <div className="pub-field">
              <label className="pub-label" htmlFor="pay-acct">Account Last 4 (Preview)</label>
              <input
                id="pay-acct"
                className="pub-input"
                maxLength={4}
                placeholder="5678"
                value={accountLast4}
                onChange={(e) => setAccountLast4(e.target.value)}
              />
            </div>

            <div className="pub-field">
              <label className="pub-label" htmlFor="tax-form">Tax Form Type</label>
              <select
                id="tax-form"
                className="pub-select"
                value={taxFormType}
                onChange={(e) => setTaxFormType(e.target.value as PayoutProfile["taxFormType"])}
              >
                <option value="not_submitted">Not submitted</option>
                <option value="W-9">W-9 (US Person / Entity)</option>
                <option value="W-8BEN">W-8BEN (Non-US Individual)</option>
                <option value="W-8BEN-E">W-8BEN-E (Non-US Entity)</option>
              </select>
            </div>

            <div className="pub-field">
              <label className="pub-label" htmlFor="tax-country">Tax Jurisdiction</label>
              <input
                id="tax-country"
                className="pub-input"
                value={taxCountry}
                onChange={(e) => setTaxCountry(e.target.value)}
              />
            </div>

            <div className="pub-field">
              <label className="pub-label" htmlFor="tax-id">Tax ID Last 4 (Preview)</label>
              <input
                id="tax-id"
                className="pub-input"
                maxLength={4}
                placeholder="9012"
                value={taxIdLast4}
                onChange={(e) => setTaxIdLast4(e.target.value)}
              />
            </div>

            <div className="pub-field full" style={{ flexDirection: "row", alignItems: "center", gap: 12 }}>
              <button type="submit" className="button button-primary">
                Save Preview Settings
              </button>
              {savedMsg && <span className="pub-hint">{savedMsg}</span>}
            </div>
          </form>
        </section>

        <section className="pub-card">
          <div className="pub-card-header">
            <div>
              <h2 className="pub-card-title">Payout History</h2>
              <p className="pub-card-sub">Completed and pending disbursements from the ledger.</p>
            </div>
            <button
              type="button"
              className="button button-secondary button-sm"
              disabled
              title="Payout requests require verified ledger balance and /api/v1/payouts"
            >
              Request Payout
            </button>
          </div>

          <div className="pub-empty">
            <Landmark size={26} />
            <h3>No payouts recorded</h3>
            <p>
              Payout transactions will appear here once your verified earnings clear the settlement threshold and <code>/api/v1/payouts</code> is active.
            </p>
          </div>
        </section>
      </div>
    </>
  );
}
