export type PaymentsId = string & { readonly __brand: "Payments" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface PaymentsReference {
  id: PaymentsId;
  status: string;
}
