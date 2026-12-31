export type WebsitesId = string & { readonly __brand: "Websites" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface WebsitesReference {
  id: WebsitesId;
  status: string;
}
