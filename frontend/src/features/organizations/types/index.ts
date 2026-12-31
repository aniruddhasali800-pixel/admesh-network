export type OrganizationsId = string & { readonly __brand: "Organizations" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface OrganizationsReference {
  id: OrganizationsId;
  status: string;
}
