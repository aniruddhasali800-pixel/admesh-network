export type PlacementsId = string & { readonly __brand: "Placements" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface PlacementsReference {
  id: PlacementsId;
  status: string;
}
