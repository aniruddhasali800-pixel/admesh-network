export type FraudId = string & { readonly __brand: "Fraud" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface FraudReference {
  id: FraudId;
  status: string;
}
