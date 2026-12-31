import { apiRequest } from "../../../lib/api-client";

export const PAYOUTS_API_PATH = "/api/v1/payouts";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadPayoutsArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(PAYOUTS_API_PATH, {}, token);
}
