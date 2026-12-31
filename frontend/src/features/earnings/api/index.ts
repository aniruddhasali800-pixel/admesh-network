import { apiRequest } from "../../../lib/api-client";

export const EARNINGS_API_PATH = "/api/v1/earnings";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadEarningsArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(EARNINGS_API_PATH, {}, token);
}
