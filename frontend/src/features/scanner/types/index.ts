export type ScannerId = string & { readonly __brand: "Scanner" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface ScannerReference {
  id: ScannerId;
  status: string;
}
