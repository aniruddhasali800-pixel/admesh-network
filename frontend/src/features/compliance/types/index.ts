export type ComplianceId = string & { readonly __brand: "Compliance" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface ComplianceReference {
  id: ComplianceId;
  status: string;
}
