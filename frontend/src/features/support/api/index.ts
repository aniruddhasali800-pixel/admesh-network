import { apiRequest } from "../../../lib/api-client";

export const SUPPORT_API_PATH = "/api/v1/admin";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadSupportArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(SUPPORT_API_PATH, {}, token);
}
