export type GamesId = string & { readonly __brand: "Games" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface GamesReference {
  id: GamesId;
  status: string;
}
