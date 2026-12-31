import { apiRequest } from "../../../lib/api-client";

export const CAMPAIGNS_API_PATH = "/api/v1/campaigns";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadCampaignsArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(CAMPAIGNS_API_PATH, {}, token);
}
