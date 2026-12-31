import { apiRequest } from "../../../lib/api-client";

export const WALLETS_API_PATH = "/api/v1/wallets";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadWalletsArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(WALLETS_API_PATH, {}, token);
}
