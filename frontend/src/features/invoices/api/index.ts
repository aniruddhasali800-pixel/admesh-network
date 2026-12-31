import { apiRequest } from "../../../lib/api-client";

export const INVOICES_API_PATH = "/api/v1/invoices";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadInvoicesArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(INVOICES_API_PATH, {}, token);
}
