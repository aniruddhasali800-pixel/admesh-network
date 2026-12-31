export type AuthenticationId = string & { readonly __brand: "Authentication" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface AuthenticationReference {
  id: AuthenticationId;
  status: string;
}
