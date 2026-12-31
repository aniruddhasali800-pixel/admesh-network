export type InvoicesId = string & { readonly __brand: "Invoices" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface InvoicesReference {
  id: InvoicesId;
  status: string;
}
