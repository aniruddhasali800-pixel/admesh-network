import { useQuery } from "@tanstack/react-query";
import { apiRequest, ApiRequestError } from "../lib/api-client";
import type { ApiHealth } from "../lib/types";
import { EARNINGS_API_PATH } from "../features/earnings/api";
import { PAYOUTS_API_PATH } from "../features/payouts/api";
import type {
  AdFormat,
  PlacementStatus,
  PublisherProfileDto,
  PublisherSettingsDto,
  VerificationChallengeViewDto,
  VerificationInstructionsDto,
  VerificationStatusSnapshotDto,
  WebsiteConfigDto,
} from "./types";

const LOCAL_DEV_ORG_ID = "11111111-1111-4111-8111-111111111111";

function devHeaders(): HeadersInit {
  // Never send development identity headers to a production API.
  if (!import.meta.env.PROD && !import.meta.env.VITE_CLERK_PUBLISHABLE_KEY) {
    return {
      "x-dev-org-id": LOCAL_DEV_ORG_ID,
      "x-dev-publisher-name": "Local Publisher Workspace",
    };
  }
  return {};
}

async function publisherRequest<T>(path: string, init: RequestInit = {}): Promise<T> {
  const demoToken = typeof window === "undefined" ? null : sessionStorage.getItem("admesh_demo_token");
  const headers = new Headers(devHeaders());
  if (init.headers) {
    new Headers(init.headers).forEach((val, key) => headers.set(key, val));
  }
  const res = await apiRequest<{ data: T }>(path, { ...init, headers }, demoToken ?? undefined);
  return res.data;
}

export interface WebsiteDto {
  id: string;
  organization_id: string;
  publisher_id: string;
  name: string;
  domain: string;
  canonical_url: string;
  category: string;
  description: string;
  country: string;
  language: string;
  status: string;
  integration_status: string;
  config_version: number;
  created_at: string;
  updated_at: string;
}

export interface PlacementDto {
  id: string;
  organization_id: string;
  website_id: string;
  name: string;
  format: AdFormat;
  width: number | null;
  height: number | null;
  responsive: boolean;
  status: PlacementStatus;
  created_at: string;
  updated_at: string;
}

export const publisherApi = {
  getMe: () => publisherRequest<PublisherProfileDto>("/api/v1/publishers/me"),

  updateProfile: (payload: {
    display_name?: string;
    contact_email?: string | null;
    country?: string;
    settings?: PublisherSettingsDto;
  }) =>
    publisherRequest<PublisherProfileDto>("/api/v1/publishers/profile", {
      method: "PATCH",
      body: JSON.stringify(payload),
    }),

  listWebsites: () => publisherRequest<WebsiteDto[]>("/api/v1/publishers/websites"),

  createWebsite: (payload: {
    name: string;
    domain: string;
    category: string;
    description: string;
    country: string;
    language: string;
  }) =>
    publisherRequest<WebsiteDto>("/api/v1/publishers/websites", {
      method: "POST",
      body: JSON.stringify(payload),
    }),

  updateWebsite: (
    id: string,
    payload: {
      name?: string;
      domain?: string;
      category?: string;
      description?: string;
      country?: string;
      language?: string;
    }
  ) =>
    publisherRequest<WebsiteDto>(`/api/v1/publishers/websites/${id}`, {
      method: "PATCH",
      body: JSON.stringify(payload),
    }),

  deleteWebsite: (id: string) =>
    publisherRequest<{ deleted: boolean; id: string }>(`/api/v1/publishers/websites/${id}`, {
      method: "DELETE",
    }),

  startVerification: (websiteId: string, method: "dns_txt" | "http_file") =>
    publisherRequest<{
      challenge: VerificationChallengeViewDto;
      instructions: VerificationInstructionsDto;
    }>(`/api/v1/publishers/websites/${websiteId}/verify`, {
      method: "POST",
      body: JSON.stringify({ method }),
    }),

  getVerification: (websiteId: string) =>
    publisherRequest<VerificationStatusSnapshotDto>(
      `/api/v1/publishers/websites/${websiteId}/verification`
    ),

  checkVerification: (websiteId: string) =>
    publisherRequest<{
      verified: boolean;
      challenge: VerificationChallengeViewDto;
      website_status: string;
      detail: string;
    }>(`/api/v1/publishers/websites/${websiteId}/verification/check`, {
      method: "POST",
    }),

  getWebsiteConfig: (websiteId: string) =>
    publisherRequest<WebsiteConfigDto>(`/api/v1/publishers/websites/${websiteId}/config`),

  listPlacements: (websiteId: string) =>
    publisherRequest<PlacementDto[]>(`/api/v1/publishers/websites/${websiteId}/placements`),

  createPlacement: (
    websiteId: string,
    payload: {
      name: string;
      format: AdFormat;
      width: number | null;
      height: number | null;
      responsive: boolean;
    }
  ) =>
    publisherRequest<PlacementDto>(`/api/v1/publishers/websites/${websiteId}/placements`, {
      method: "POST",
      body: JSON.stringify(payload),
    }),

  updatePlacement: (
    placementId: string,
    payload: {
      name?: string;
      format?: AdFormat;
      width?: number | null;
      height?: number | null;
      responsive?: boolean;
      status?: PlacementStatus;
    }
  ) =>
    publisherRequest<PlacementDto>(`/api/v1/publishers/placements/${placementId}`, {
      method: "PATCH",
      body: JSON.stringify(payload),
    }),

  deletePlacement: (placementId: string) =>
    publisherRequest<{ deleted: boolean; id: string }>(
      `/api/v1/publishers/placements/${placementId}`,
      { method: "DELETE" }
    ),
};

export interface EndpointProbeResult {
  endpoint: string;
  reachable: boolean;
  implemented: boolean;
  status: number | null;
  code: string;
  message: string;
}

export async function probeEndpoint(endpoint: string, token?: string): Promise<EndpointProbeResult> {
  try {
    const demoToken = token ?? (typeof window === "undefined" ? undefined : sessionStorage.getItem("admesh_demo_token") ?? undefined);
    await apiRequest<unknown>(endpoint, { method: "GET", headers: devHeaders() }, demoToken);
    return {
      endpoint,
      reachable: true,
      implemented: true,
      status: 200,
      code: "ok",
      message: "Endpoint responded 200 OK.",
    };
  } catch (err) {
    if (err instanceof ApiRequestError) {
      return {
        endpoint,
        reachable: true,
        implemented: false,
        status: err.status,
        code: err.code,
        message: err.message,
      };
    }
    return {
      endpoint,
      reachable: false,
      implemented: false,
      status: null,
      code: "unreachable",
      message: err instanceof Error ? err.message : "Backend API could not be reached.",
    };
  }
}

export function useBackendHealth() {
  return useQuery({
    queryKey: ["publisher", "health"],
    queryFn: () => apiRequest<ApiHealth>("/api/v1/health"),
    retry: false,
  });
}

export function useEndpointProbe(endpoint: string, queryKeySuffix: string) {
  return useQuery({
    queryKey: ["publisher", "probe", queryKeySuffix, endpoint],
    queryFn: () => probeEndpoint(endpoint),
    retry: false,
  });
}

export const PUBLISHER_ENDPOINTS = {
  websites: "/api/v1/publishers/websites",
  domains: "/api/v1/publishers/websites",
  placements: "/api/v1/publishers/websites",
  earnings: EARNINGS_API_PATH,
  payouts: PAYOUTS_API_PATH,
  analytics: "/api/v1/analytics",
  apiKeys: "/api/v1/me",
  delivery: "/api/v1/ads",
} as const;
