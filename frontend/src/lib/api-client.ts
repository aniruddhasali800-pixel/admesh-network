const configuredBaseUrl = (import.meta.env.VITE_API_BASE_URL as string | undefined)?.trim();
const baseUrl = (configuredBaseUrl || "").replace(/\/+$/, "");

function buildApiUrl(path: string): string {
  if (import.meta.env.PROD && !baseUrl) {
    throw new Error(
      "VITE_API_BASE_URL is not configured. Set it to the AdMesh backend URL in Vercel and redeploy.",
    );
  }
  return `${baseUrl}${path}`;
}

export function resolveApiUrl(path: string): string {
  return buildApiUrl(path);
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
  const url = buildApiUrl(path);
  let response: Response;
  try {
    response = await fetch(url, { ...init, headers });
  } catch (err) {
    const target = baseUrl || window.location.origin;
    const reason = err instanceof Error ? err.message : "Network error";
    throw new Error(
      `Cannot reach backend API at ${target} (${reason}). Verify the backend is running, VITE_API_BASE_URL is correct, and CORS allows ${window.location.origin}.`,
    );
  }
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
