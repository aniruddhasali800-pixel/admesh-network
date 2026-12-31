import { apiRequest } from "../../../lib/api-client";

export const GAMES_API_PATH = "/api/v1/games";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadGamesArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(GAMES_API_PATH, {}, token);
}
