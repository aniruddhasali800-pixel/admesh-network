export type OnboardingId = string & { readonly __brand: "Onboarding" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface OnboardingReference {
  id: OnboardingId;
  status: string;
}
