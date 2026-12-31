import { apiRequest } from "../../../lib/api-client";

export const TRACKING_API_PATH = "/api/v1/impressions";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadTrackingArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(TRACKING_API_PATH, {}, token);
}
