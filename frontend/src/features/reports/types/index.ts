export type ReportsId = string & { readonly __brand: "Reports" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface ReportsReference {
  id: ReportsId;
  status: string;
}
