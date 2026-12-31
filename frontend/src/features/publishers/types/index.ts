export type PublishersId = string & { readonly __brand: "Publishers" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface PublishersReference {
  id: PublishersId;
  status: string;
}
