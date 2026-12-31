import { apiRequest } from "../../../lib/api-client";

export const SETTINGS_API_PATH = "/api/v1/organizations";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadSettingsArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(SETTINGS_API_PATH, {}, token);
}
