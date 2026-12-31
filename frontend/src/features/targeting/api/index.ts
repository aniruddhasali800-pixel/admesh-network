import { apiRequest } from "../../../lib/api-client";

export const TARGETING_API_PATH = "/api/v1/targeting";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadTargetingArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(TARGETING_API_PATH, {}, token);
}
