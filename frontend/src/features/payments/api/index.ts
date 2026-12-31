import { apiRequest } from "../../../lib/api-client";

export const PAYMENTS_API_PATH = "/api/v1/payments";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadPaymentsArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(PAYMENTS_API_PATH, {}, token);
}
