export type CampaignsId = string & { readonly __brand: "Campaigns" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface CampaignsReference {
  id: CampaignsId;
  status: string;
}
