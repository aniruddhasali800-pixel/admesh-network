import { apiRequest } from "../../../lib/api-client";

export const ADVERTISERS_API_PATH = "/api/v1/advertisers";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadAdvertisersArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(ADVERTISERS_API_PATH, {}, token);
}
