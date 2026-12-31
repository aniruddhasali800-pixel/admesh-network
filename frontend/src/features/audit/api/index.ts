import { apiRequest } from "../../../lib/api-client";

export const AUDIT_API_PATH = "/api/v1/admin";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadAuditArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(AUDIT_API_PATH, {}, token);
}
