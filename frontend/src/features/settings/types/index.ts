export type SettingsId = string & { readonly __brand: "Settings" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface SettingsReference {
  id: SettingsId;
  status: string;
}
