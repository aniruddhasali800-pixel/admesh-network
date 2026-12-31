export type PayoutsId = string & { readonly __brand: "Payouts" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface PayoutsReference {
  id: PayoutsId;
  status: string;
}
