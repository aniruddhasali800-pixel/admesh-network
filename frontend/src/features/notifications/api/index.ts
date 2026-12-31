import { apiRequest } from "../../../lib/api-client";

export const NOTIFICATIONS_API_PATH = "/api/v1/notifications";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadNotificationsArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(NOTIFICATIONS_API_PATH, {}, token);
}
