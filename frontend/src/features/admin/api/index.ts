import { apiRequest } from "../../../lib/api-client";

export const ADMIN_API_PATH = "/api/v1/admin";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadAdminArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(ADMIN_API_PATH, {}, token);
}
