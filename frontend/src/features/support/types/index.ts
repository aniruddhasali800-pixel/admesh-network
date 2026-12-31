export type SupportId = string & { readonly __brand: "Support" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface SupportReference {
  id: SupportId;
  status: string;
}
