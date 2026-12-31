import { apiRequest } from "../../../lib/api-client";

export const ONBOARDING_API_PATH = "/api/v1/organizations";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadOnboardingArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(ONBOARDING_API_PATH, {}, token);
}
