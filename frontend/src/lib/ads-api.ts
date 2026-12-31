import { apiRequest, resolveApiUrl } from "./api-client";

const LOCAL_DEV_ORG_ID = "11111111-1111-4111-8111-111111111111";

export type AdStatus = "draft" | "ready" | "active" | "paused";

export interface BusinessAd {
  id: string;
  organization_id: string;
  title: string;
  description: string;
  destination_url: string;
  format: string;
  status: AdStatus;
  has_video: boolean;
  video_url: string | null;
  video_content_type: string | null;
  video_original_name: string | null;
  video_size_bytes: number | null;
  created_at: string;
  updated_at: string;
}

function authHeaders(): HeadersInit {
  if (!import.meta.env.VITE_CLERK_PUBLISHABLE_KEY) {
    return {
      "x-dev-org-id": LOCAL_DEV_ORG_ID,
      "x-dev-publisher-name": "Business Advertiser Workspace",
    };
  }
  return {};
}

export function adVideoSrc(videoUrl: string | null): string | null {
  return videoUrl ? resolveApiUrl(videoUrl) : null;
}

export const adsApi = {
  async listAds(): Promise<BusinessAd[]> {
    const res = await apiRequest<{ data: BusinessAd[] }>("/api/v1/ads", {
      method: "GET",
      headers: authHeaders(),
    });
    return res.data;
  },

  async createAd(input: {
    title: string;
    description: string;
    destination_url: string;
  }): Promise<BusinessAd> {
    const res = await apiRequest<{ data: BusinessAd }>("/api/v1/ads", {
      method: "POST",
      headers: authHeaders(),
      body: JSON.stringify(input),
    });
    return res.data;
  },

  async uploadVideo(adId: string, file: File): Promise<BusinessAd> {
    const contentType = file.type || "video/mp4";
    const safeHeaderName = file.name.replace(/[^\x20-\x7E]/g, "_").trim() || "ad-video.mp4";
    const headers = new Headers(authHeaders());
    headers.set("Content-Type", contentType);
    headers.set("x-file-name", safeHeaderName);
    headers.set("Accept", "application/json");

    const url = resolveApiUrl(`/api/v1/ads/${adId}/video`);
    let response: Response;
    try {
      response = await fetch(url, {
        method: "PUT",
        headers,
        body: file,
      });
    } catch (err) {
      const reason = err instanceof Error ? err.message : "Network error";
      throw new Error(
        `Video upload could not reach backend (${reason}). Verify the backend is running, CORS allows ${window.location.origin}, and the video is under 25 MB.`,
      );
    }
    const payload: unknown = await response.json().catch(() => undefined);
    if (!response.ok) {
      const apiErr = payload as { error?: { message?: string } } | undefined;
      throw new Error(apiErr?.error?.message ?? `Video upload failed (${response.status})`);
    }
    return (payload as { data: BusinessAd }).data;
  },

  async updateStatus(adId: string, status: AdStatus): Promise<BusinessAd> {
    const res = await apiRequest<{ data: BusinessAd }>(`/api/v1/ads/${adId}`, {
      method: "PATCH",
      headers: authHeaders(),
      body: JSON.stringify({ status }),
    });
    return res.data;
  },

  async deleteAd(adId: string): Promise<void> {
    await apiRequest<{ data: { deleted: boolean; id: string } }>(`/api/v1/ads/${adId}`, {
      method: "DELETE",
      headers: authHeaders(),
    });
  },
};
