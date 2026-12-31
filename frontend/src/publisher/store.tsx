import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type PropsWithChildren,
} from "react";
import type {
  AdFormat,
  AdPlacement,
  ApiKeyPermission,
  PayoutProfile,
  PlacementStatus,
  PublisherApiKey,
  PublisherProfileDto,
  PublisherSettingsDto,
  PublisherWebsite,
  VerificationInstructionsDto,
  VerificationMethod,
  VerificationStatus,
  VerificationStatusSnapshotDto,
  WebsiteCategory,
  WebsiteConfigDto,
} from "./types";
import { publisherApi, type PlacementDto, type WebsiteDto } from "./api";

export interface CreateWebsiteInput {
  name: string;
  domain: string;
  category: WebsiteCategory;
  description: string;
  country: string;
  language: string;
}

export interface CreatePlacementInput {
  websiteId: string;
  name: string;
  format: AdFormat;
  width: number | "auto";
  height: number | "auto";
  responsive: boolean;
}

export interface CreateApiKeyInput {
  name: string;
  permissions: ApiKeyPermission[];
  expiresAt: string | null;
}

interface PublisherStoreValue {
  publisherId: string;
  profile: PublisherProfileDto | null;
  backendConnected: boolean;
  loading: boolean;
  backendError: string | null;
  websites: PublisherWebsite[];
  placements: AdPlacement[];
  apiKeys: PublisherApiKey[];
  payoutProfile: PayoutProfile;
  verificationInstructionsBySite: Record<string, VerificationInstructionsDto>;
  verificationSnapshotsBySite: Record<string, VerificationStatusSnapshotDto>;
  websiteConfigsBySite: Record<string, WebsiteConfigDto>;
  refreshAll: () => Promise<void>;
  updateProfile: (patch: {
    display_name?: string;
    contact_email?: string | null;
    country?: string;
    settings?: PublisherSettingsDto;
  }) => Promise<PublisherProfileDto>;
  addWebsite: (input: CreateWebsiteInput) => Promise<PublisherWebsite>;
  updateWebsite: (id: string, patch: Partial<CreateWebsiteInput>) => Promise<void>;
  removeWebsite: (id: string) => Promise<void>;
  setVerificationMethod: (id: string, method: VerificationMethod) => void;
  startVerificationChallenge: (
    id: string,
    method: "dns_txt" | "http_file"
  ) => Promise<VerificationInstructionsDto>;
  loadVerificationSnapshot: (id: string) => Promise<VerificationStatusSnapshotDto>;
  runVerificationCheck: (id: string) => Promise<{ confirmed: boolean; message: string }>;
  loadWebsiteConfig: (id: string) => Promise<WebsiteConfigDto>;
  addPlacement: (input: CreatePlacementInput) => Promise<AdPlacement>;
  updatePlacement: (
    id: string,
    patch: Partial<{
      name: string;
      format: AdFormat;
      width: number | "auto";
      height: number | "auto";
      responsive: boolean;
      status: PlacementStatus;
    }>
  ) => Promise<void>;
  removePlacement: (id: string) => Promise<void>;
  createApiKeyPreview: (input: CreateApiKeyInput) => PublisherApiKey;
  rotateApiKeyPreview: (id: string) => void;
  revokeApiKeyPreview: (id: string) => void;
  updatePayoutProfile: (patch: Partial<PayoutProfile>) => void;
}

const PublisherStoreContext = createContext<PublisherStoreValue | null>(null);

function mapWebsiteStatus(raw: string): VerificationStatus {
  if (raw === "verified" || raw === "active") return "verified";
  if (raw === "failed") return "failed";
  if (raw === "expired") return "expired";
  if (raw === "pending_verification" || raw === "pending") return "pending";
  return "unverified";
}

function mapWebsiteDto(
  dto: WebsiteDto,
  existing?: PublisherWebsite
): PublisherWebsite {
  return {
    id: dto.id,
    publisherId: dto.publisher_id,
    name: dto.name,
    domain: dto.domain,
    canonicalUrl: dto.canonical_url,
    category: dto.category,
    description: dto.description,
    country: dto.country,
    language: dto.language,
    verificationStatus: mapWebsiteStatus(dto.status),
    verificationMethod: existing?.verificationMethod ?? "dns_txt",
    verificationToken: existing?.verificationToken ?? "(issue challenge to generate token)",
    verificationLastCheckedAt: existing?.verificationLastCheckedAt,
    verificationMessage: existing?.verificationMessage,
    integrationStatus:
      dto.integration_status === "ready_for_sdk_integration"
        ? "ready_for_sdk_integration"
        : dto.integration_status === "pending_domain_verification"
          ? "pending_domain_verification"
          : "not_configured",
    configVersion: dto.config_version,
    createdAt: dto.created_at.slice(0, 10),
    updatedAt: dto.updated_at.slice(0, 10),
  };
}

function mapPlacementDto(dto: PlacementDto): AdPlacement {
  return {
    id: dto.id,
    websiteId: dto.website_id,
    name: dto.name,
    format: dto.format,
    width: dto.width ?? "auto",
    height: dto.height ?? "auto",
    responsive: dto.responsive,
    status: dto.status,
    createdAt: dto.created_at.slice(0, 10),
  };
}

const INITIAL_API_KEYS: PublisherApiKey[] = [
  {
    id: "key_preview_delivery",
    name: "Server Integration Preview",
    maskedPreview: "ns_pub_preview_••••_7a9c (not a live secret)",
    permissions: ["websites:read", "placements:read", "analytics:read"],
    expiresAt: null,
    status: "preview_only",
    lastUsedAt: null,
    createdAt: "2026-12-31",
  },
];

const INITIAL_PAYOUT_PROFILE: PayoutProfile = {
  accountHolder: "",
  payoutMethod: "bank_transfer",
  bankName: "",
  routingLast4: "",
  accountLast4: "",
  currency: "USD",
  taxFormType: "not_submitted",
  taxIdLast4: "",
  taxCountry: "United States",
};

export function PublisherStoreProvider({ children }: PropsWithChildren) {
  const [profile, setProfile] = useState<PublisherProfileDto | null>(null);
  const [backendConnected, setBackendConnected] = useState(false);
  const [loading, setLoading] = useState(true);
  const [backendError, setBackendError] = useState<string | null>(null);

  const [websites, setWebsites] = useState<PublisherWebsite[]>([]);
  const [placements, setPlacements] = useState<AdPlacement[]>([]);
  const [verificationInstructionsBySite, setVerificationInstructionsBySite] = useState<
    Record<string, VerificationInstructionsDto>
  >({});
  const [verificationSnapshotsBySite, setVerificationSnapshotsBySite] = useState<
    Record<string, VerificationStatusSnapshotDto>
  >({});
  const [websiteConfigsBySite, setWebsiteConfigsBySite] = useState<
    Record<string, WebsiteConfigDto>
  >({});

  const [apiKeys, setApiKeys] = useState<PublisherApiKey[]>(INITIAL_API_KEYS);
  const [payoutProfile, setPayoutProfile] = useState<PayoutProfile>(INITIAL_PAYOUT_PROFILE);

  const refreshAll = useCallback(async () => {
    setLoading(true);
    try {
      const [me, siteDtos] = await Promise.all([
        publisherApi.getMe(),
        publisherApi.listWebsites(),
      ]);
      setProfile(me);
      setBackendConnected(true);
      setBackendError(null);

      setWebsites((prev) =>
        siteDtos.map((dto) =>
          mapWebsiteDto(
            dto,
            prev.find((w) => w.id === dto.id)
          )
        )
      );

      const placementLists = await Promise.all(
        siteDtos.map((s) => publisherApi.listPlacements(s.id).catch(() => []))
      );
      setPlacements(placementLists.flat().map(mapPlacementDto));
    } catch (err) {
      setBackendConnected(false);
      setBackendError(
        err instanceof Error ? err.message : "Failed to connect to Publisher backend API."
      );
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refreshAll();
  }, [refreshAll]);

  const value = useMemo<PublisherStoreValue>(() => {
    const publisherId = profile?.id ?? "not_connected";

    return {
      publisherId,
      profile,
      backendConnected,
      loading,
      backendError,
      websites,
      placements,
      apiKeys,
      payoutProfile,
      verificationInstructionsBySite,
      verificationSnapshotsBySite,
      websiteConfigsBySite,
      refreshAll,

      updateProfile: async (patch) => {
        const updated = await publisherApi.updateProfile(patch);
        setProfile(updated);
        return updated;
      },

      addWebsite: async (input) => {
        const dto = await publisherApi.createWebsite(input);
        const mapped = mapWebsiteDto(dto);
        setWebsites((prev) => [mapped, ...prev]);
        return mapped;
      },

      updateWebsite: async (id, patch) => {
        const dto = await publisherApi.updateWebsite(id, patch);
        setWebsites((prev) =>
          prev.map((w) => (w.id === id ? mapWebsiteDto(dto, w) : w))
        );
      },

      removeWebsite: async (id) => {
        await publisherApi.deleteWebsite(id);
        setWebsites((prev) => prev.filter((w) => w.id !== id));
        setPlacements((prev) => prev.filter((p) => p.websiteId !== id));
      },

      setVerificationMethod: (id, method) => {
        setWebsites((prev) =>
          prev.map((w) => (w.id === id ? { ...w, verificationMethod: method } : w))
        );
      },

      startVerificationChallenge: async (id, method) => {
        const res = await publisherApi.startVerification(id, method);
        setVerificationInstructionsBySite((prev) => ({
          ...prev,
          [id]: res.instructions,
        }));
        const token =
          res.instructions.dns_value ??
          res.instructions.http_file_content ??
          "(token issued)";
        setWebsites((prev) =>
          prev.map((w) =>
            w.id === id
              ? {
                  ...w,
                  verificationMethod: method,
                  verificationStatus: mapWebsiteStatus(res.challenge.status),
                  verificationToken: token,
                  verificationMessage: "Challenge issued. Publish the record/file and click Run Verification Check.",
                }
              : w
          )
        );
        const snap = await publisherApi.getVerification(id);
        setVerificationSnapshotsBySite((prev) => ({ ...prev, [id]: snap }));
        return res.instructions;
      },

      loadVerificationSnapshot: async (id) => {
        const snap = await publisherApi.getVerification(id);
        setVerificationSnapshotsBySite((prev) => ({ ...prev, [id]: snap }));
        return snap;
      },

      runVerificationCheck: async (id) => {
        const res = await publisherApi.checkVerification(id);
        const snap = await publisherApi.getVerification(id);
        setVerificationSnapshotsBySite((prev) => ({ ...prev, [id]: snap }));

        setWebsites((prev) =>
          prev.map((w) =>
            w.id === id
              ? {
                  ...w,
                  verificationStatus: res.verified
                    ? "verified"
                    : mapWebsiteStatus(res.challenge.status),
                  verificationLastCheckedAt: new Date().toLocaleTimeString(),
                  verificationMessage: res.detail,
                }
              : w
          )
        );
        return { confirmed: res.verified, message: res.detail };
      },

      loadWebsiteConfig: async (id) => {
        const cfg = await publisherApi.getWebsiteConfig(id);
        setWebsiteConfigsBySite((prev) => ({ ...prev, [id]: cfg }));
        return cfg;
      },

      addPlacement: async (input) => {
        const dto = await publisherApi.createPlacement(input.websiteId, {
          name: input.name,
          format: input.format,
          width: input.width === "auto" ? null : input.width,
          height: input.height === "auto" ? null : input.height,
          responsive: input.responsive,
        });
        const mapped = mapPlacementDto(dto);
        setPlacements((prev) => [mapped, ...prev]);
        return mapped;
      },

      updatePlacement: async (id, patch) => {
        const dto = await publisherApi.updatePlacement(id, {
          name: patch.name,
          format: patch.format,
          width:
            patch.width === undefined
              ? undefined
              : patch.width === "auto"
                ? null
                : patch.width,
          height:
            patch.height === undefined
              ? undefined
              : patch.height === "auto"
                ? null
                : patch.height,
          responsive: patch.responsive,
          status: patch.status,
        });
        const mapped = mapPlacementDto(dto);
        setPlacements((prev) => prev.map((p) => (p.id === id ? mapped : p)));
      },

      removePlacement: async (id) => {
        await publisherApi.deletePlacement(id);
        setPlacements((prev) => prev.filter((p) => p.id !== id));
      },

      createApiKeyPreview: (input) => {
        const suffix = Math.random().toString(36).slice(2, 6);
        const created: PublisherApiKey = {
          id: `key_${suffix}`,
          name: input.name.trim(),
          maskedPreview: `ns_pub_preview_••••_${suffix} (frontend preview)`,
          permissions: input.permissions,
          expiresAt: input.expiresAt,
          status: "preview_only",
          lastUsedAt: null,
          createdAt: new Date().toISOString().slice(0, 10),
        };
        setApiKeys((prev) => [created, ...prev]);
        return created;
      },

      rotateApiKeyPreview: (id) => {
        const suffix = Math.random().toString(36).slice(2, 6);
        setApiKeys((prev) =>
          prev.map((k) =>
            k.id === id
              ? {
                  ...k,
                  maskedPreview: `ns_pub_preview_••••_${suffix} (rotated preview)`,
                  status: "rotated_preview",
                }
              : k
          )
        );
      },

      revokeApiKeyPreview: (id) => {
        setApiKeys((prev) =>
          prev.map((k) => (k.id === id ? { ...k, status: "revoked" } : k))
        );
      },

      updatePayoutProfile: (patch) => {
        setPayoutProfile((prev) => ({
          ...prev,
          ...patch,
          updatedAt: new Date().toLocaleTimeString(),
        }));
      },
    };
  }, [
    profile,
    backendConnected,
    loading,
    backendError,
    websites,
    placements,
    apiKeys,
    payoutProfile,
    verificationInstructionsBySite,
    verificationSnapshotsBySite,
    websiteConfigsBySite,
    refreshAll,
  ]);

  return <PublisherStoreContext.Provider value={value}>{children}</PublisherStoreContext.Provider>;
}

export function usePublisherStore(): PublisherStoreValue {
  const ctx = useContext(PublisherStoreContext);
  if (!ctx) {
    throw new Error("usePublisherStore must be used inside PublisherStoreProvider");
  }
  return ctx;
}
