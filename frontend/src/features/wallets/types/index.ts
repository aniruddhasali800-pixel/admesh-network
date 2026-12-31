export type WalletsId = string & { readonly __brand: "Wallets" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface WalletsReference {
  id: WalletsId;
  status: string;
}
