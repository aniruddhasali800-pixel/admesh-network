const DEFAULT_PROD_API_BASE_URL = "https://youpi-pg-checkout.onrender.com";
const configuredBaseUrl = (import.meta.env.VITE_API_BASE_URL as string | undefined)?.trim();
const baseUrl = (configuredBaseUrl || (import.meta.env.PROD ? DEFAULT_PROD_API_BASE_URL : "")).replace(/\/$/, "");

export function resolveApiUrl(path: string): string {
  return `${baseUrl}${path}`;
}

export class ApiRequestError extends Error {
  constructor(
    public readonly status: number,
    public readonly code: string,
    message: string,
    public readonly requestId?: string,
  ) {
    super(message);
    this.name = "ApiRequestError";
  }
}

export async function apiRequest<T>(path: string, init: RequestInit = {}, token?: string): Promise<T> {
  const headers = new Headers(init.headers);
  headers.set("Accept", "application/json");
  if (init.body && !headers.has("Content-Type")) headers.set("Content-Type", "application/json");
  if (token) headers.set("Authorization", `Bearer ${token}`);
  const response = await fetch(`${baseUrl}${path}`, { ...init, headers });
  const body: unknown = await response.json().catch(() => undefined);
  if (!response.ok) {
    const apiError = body as { error?: { code?: string; message?: string; request_id?: string } } | undefined;
    throw new ApiRequestError(
      response.status,
      apiError?.error?.code ?? "request_failed",
      apiError?.error?.message ?? `Request failed (${response.status})`,
      apiError?.error?.request_id,
    );
  }
  return body as T;
}
