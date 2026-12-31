export type DomainsId = string & { readonly __brand: "Domains" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface DomainsReference {
  id: DomainsId;
  status: string;
}
