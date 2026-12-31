import { apiRequest } from "../../../lib/api-client";

export const MODERATION_API_PATH = "/api/v1/admin";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadModerationArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(MODERATION_API_PATH, {}, token);
}
