export type CreativesId = string & { readonly __brand: "Creatives" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface CreativesReference {
  id: CreativesId;
  status: string;
}
