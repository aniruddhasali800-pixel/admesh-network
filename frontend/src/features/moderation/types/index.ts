export type ModerationId = string & { readonly __brand: "Moderation" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface ModerationReference {
  id: ModerationId;
  status: string;
}
