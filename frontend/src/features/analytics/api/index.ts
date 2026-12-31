import { apiRequest } from "../../../lib/api-client";

export const ANALYTICS_API_PATH = "/api/v1/analytics";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadAnalyticsArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(ANALYTICS_API_PATH, {}, token);
}
