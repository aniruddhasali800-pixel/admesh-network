import { apiRequest } from "../../../lib/api-client";

export const COMPLIANCE_API_PATH = "/api/v1/admin";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadComplianceArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(COMPLIANCE_API_PATH, {}, token);
}
