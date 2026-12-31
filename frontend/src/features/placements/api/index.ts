import { apiRequest } from "../../../lib/api-client";

export const PLACEMENTS_API_PATH = "/api/v1/placements";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadPlacementsArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(PLACEMENTS_API_PATH, {}, token);
}
