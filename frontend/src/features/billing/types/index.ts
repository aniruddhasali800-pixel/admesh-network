export type BillingId = string & { readonly __brand: "Billing" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface BillingReference {
  id: BillingId;
  status: string;
}
