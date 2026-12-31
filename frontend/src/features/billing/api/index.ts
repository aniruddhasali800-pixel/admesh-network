import { apiRequest } from "../../../lib/api-client";

export const BILLING_API_PATH = "/api/v1/billing";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadBillingArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(BILLING_API_PATH, {}, token);
}
