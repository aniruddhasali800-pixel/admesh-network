export type AuditId = string & { readonly __brand: "Audit" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface AuditReference {
  id: AuditId;
  status: string;
}
