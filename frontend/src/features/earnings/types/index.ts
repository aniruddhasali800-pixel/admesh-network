export type EarningsId = string & { readonly __brand: "Earnings" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface EarningsReference {
  id: EarningsId;
  status: string;
}
