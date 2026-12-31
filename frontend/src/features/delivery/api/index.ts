import { apiRequest } from "../../../lib/api-client";

export const DELIVERY_API_PATH = "/api/v1/ads";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadDeliveryArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(DELIVERY_API_PATH, {}, token);
}
