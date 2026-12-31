export type LedgerId = string & { readonly __brand: "Ledger" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface LedgerReference {
  id: LedgerId;
  status: string;
}
