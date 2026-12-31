import { apiRequest } from "../../../lib/api-client";

export const REPORTS_API_PATH = "/api/v1/reports";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadReportsArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(REPORTS_API_PATH, {}, token);
}
