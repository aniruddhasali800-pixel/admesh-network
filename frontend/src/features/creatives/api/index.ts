import { apiRequest } from "../../../lib/api-client";

export const CREATIVES_API_PATH = "/api/v1/creatives";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadCreativesArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(CREATIVES_API_PATH, {}, token);
}
