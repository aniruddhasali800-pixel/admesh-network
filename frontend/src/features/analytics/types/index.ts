export type AnalyticsId = string & { readonly __brand: "Analytics" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface AnalyticsReference {
  id: AnalyticsId;
  status: string;
}
