export { featureCatalog } from "./catalog";
export type { FeatureGroup, FeatureState, ProductFeature } from "./catalog";
import { featureCatalog } from "./catalog";

const endpointByFeature: Record<string, string> = {
  authentication: "/api/v1/me", organizations: "/api/v1/organizations", advertisers: "/api/v1/advertisers",
  publishers: "/api/v1/publishers", websites: "/api/v1/websites", domains: "/api/v1/domains", scanner: "/api/v1/scans",
  games: "/api/v1/games", placements: "/api/v1/placements", campaigns: "/api/v1/campaigns", creatives: "/api/v1/creatives",
  targeting: "/api/v1/targeting", delivery: "/api/v1/ads", tracking: "/api/v1/impressions", payments: "/api/v1/payments",
  wallets: "/api/v1/wallets", billing: "/api/v1/billing", invoices: "/api/v1/invoices", ledger: "/api/v1/transactions",
  earnings: "/api/v1/earnings", payouts: "/api/v1/payouts", notifications: "/api/v1/notifications", analytics: "/api/v1/analytics",
  reports: "/api/v1/reports", moderation: "/api/v1/admin", fraud: "/api/v1/admin", audit: "/api/v1/admin",
  compliance: "/api/v1/admin", support: "/api/v1/admin", admin: "/api/v1/admin", onboarding: "/api/v1/organizations", settings: "/api/v1/organizations",
};

export const featureModules = featureCatalog.map((feature) => ({
  ...feature,
  apiPath: endpointByFeature[feature.id] ?? "/api/v1/admin",
}));
