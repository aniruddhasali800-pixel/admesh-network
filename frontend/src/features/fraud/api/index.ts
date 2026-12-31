import { apiRequest } from "../../../lib/api-client";

export const FRAUD_API_PATH = "/api/v1/admin";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadFraudArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(FRAUD_API_PATH, {}, token);
}
