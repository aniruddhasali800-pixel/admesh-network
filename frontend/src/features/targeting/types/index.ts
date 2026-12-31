export type TargetingId = string & { readonly __brand: "Targeting" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface TargetingReference {
  id: TargetingId;
  status: string;
}
