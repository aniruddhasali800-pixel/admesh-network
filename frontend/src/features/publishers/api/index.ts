import { apiRequest } from "../../../lib/api-client";

export const PUBLISHERS_API_PATH = "/api/v1/publishers";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadPublishersArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(PUBLISHERS_API_PATH, {}, token);
}
