export type NotificationsId = string & { readonly __brand: "Notifications" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface NotificationsReference {
  id: NotificationsId;
  status: string;
}
