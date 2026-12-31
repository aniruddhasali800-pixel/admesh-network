export type AdminId = string & { readonly __brand: "Admin" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface AdminReference {
  id: AdminId;
  status: string;
}
