import { apiRequest } from "../../../lib/api-client";

export const SCANNER_API_PATH = "/api/v1/scans";

// The corresponding Rust route currently returns an explicit 501 response.
export function loadScannerArea<T>(token?: string): Promise<T> {
  return apiRequest<T>(SCANNER_API_PATH, {}, token);
}
