export type DeliveryId = string & { readonly __brand: "Delivery" };

// Extend with API-specific DTOs when the backend contract is implemented.
export interface DeliveryReference {
  id: DeliveryId;
  status: string;
}
