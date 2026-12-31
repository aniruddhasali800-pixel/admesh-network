import { apiRequest } from "../../../lib/api-client";

export const AUTHENTICATION_API_PATH = "/api/v1/me";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadAuthenticationArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(AUTHENTICATION_API_PATH, {}, token);
}
