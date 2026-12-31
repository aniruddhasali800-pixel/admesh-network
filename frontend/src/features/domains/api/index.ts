import { apiRequest } from "../../../lib/api-client";

export const DOMAINS_API_PATH = "/api/v1/domains";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadDomainsArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(DOMAINS_API_PATH, {}, token);
}
