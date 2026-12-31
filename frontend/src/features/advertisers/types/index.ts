export type AdvertisersId = string & { readonly __brand: "Advertisers" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface AdvertisersReference {
  id: AdvertisersId;
  status: string;
}
