export type TrackingId = string & { readonly __brand: "Tracking" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface TrackingReference {
  id: TrackingId;
  status: string;
}
