import { apiRequest } from "../../../lib/api-client";

export const WEBSITES_API_PATH = "/api/v1/websites";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadWebsitesArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(WEBSITES_API_PATH, {}, token);
}
