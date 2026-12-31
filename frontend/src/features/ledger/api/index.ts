import { apiRequest } from "../../../lib/api-client";

export const LEDGER_API_PATH = "/api/v1/transactions";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadLedgerArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(LEDGER_API_PATH, {}, token);
}
