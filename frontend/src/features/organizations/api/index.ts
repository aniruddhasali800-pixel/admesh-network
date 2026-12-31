import { apiRequest } from "../../../lib/api-client";

export const ORGANIZATIONS_API_PATH = "/api/v1/organizations";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadOrganizationsArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(ORGANIZATIONS_API_PATH, {}, token);
}
