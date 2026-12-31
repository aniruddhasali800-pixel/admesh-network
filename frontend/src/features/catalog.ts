export type FeatureGroup = "workspace" | "advertiser" | "publisher" | "platform";
export type FeatureState = "planned" | "needs-api" | "later";

export interface ProductFeature {
  id: string;
  title: string;
  summary: string;
  group: FeatureGroup;
  state: FeatureState;
}

export const featureCatalog: ProductFeature[] = [
  { id: "authentication", title: "Authentication", summary: "Clerk sign-in, sign-up, session UI, and current account profile.", group: "workspace", state: "needs-api" },
  { id: "campaigns", title: "Campaign management", summary: "Create, schedule, pause, and budget advertising campaigns.", group: "advertiser", state: "needs-api" },
  { id: "creatives", title: "Creative library", summary: "Upload, review, version, and organize ad creatives.", group: "advertiser", state: "needs-api" },
  { id: "targeting", title: "Campaign targeting", summary: "Choose content, region, language, device, site, and game targeting.", group: "advertiser", state: "needs-api" },
  { id: "wallets", title: "Advertiser wallet", summary: "View available funds and campaign reservations.", group: "advertiser", state: "needs-api" },
  { id: "websites", title: "Website inventory", summary: "Register sites, verify domains, and manage placements.", group: "publisher", state: "needs-api" },
  { id: "scanner", title: "Website scanning", summary: "Review metadata, categories, and scan history.", group: "publisher", state: "needs-api" },
  { id: "games", title: "Game inventory", summary: "Register Unity and Unreal games and their placements.", group: "publisher", state: "needs-api" },
  { id: "placements", title: "Ad placements", summary: "Manage approved ad spaces across websites and games.", group: "publisher", state: "needs-api" },
  { id: "earnings", title: "Publisher earnings", summary: "Review pending, approved, held, and withdrawable revenue.", group: "publisher", state: "needs-api" },
  { id: "payouts", title: "Payout requests", summary: "Request and track publisher withdrawals.", group: "publisher", state: "needs-api" },
  { id: "analytics", title: "Performance analytics", summary: "Explore delivery, fill, spend, and revenue reporting.", group: "workspace", state: "needs-api" },
  { id: "notifications", title: "Notifications", summary: "See approvals, billing events, scan results, and security notices.", group: "workspace", state: "needs-api" },
  { id: "organizations", title: "Organization and team", summary: "Manage business profiles, members, roles, and access.", group: "workspace", state: "needs-api" },
  { id: "advertisers", title: "Advertiser accounts", summary: "Complete business onboarding and review advertiser account status.", group: "advertiser", state: "needs-api" },
  { id: "publishers", title: "Publisher accounts", summary: "Complete publisher onboarding and manage publisher profile status.", group: "publisher", state: "needs-api" },
  { id: "domains", title: "Domain verification", summary: "Verify website ownership using DNS TXT or an HTTP verification file.", group: "publisher", state: "needs-api" },
  { id: "delivery", title: "Ad delivery", summary: "Request eligible ads, receive no-fill responses, and inspect delivery IDs.", group: "workspace", state: "needs-api" },
  { id: "tracking", title: "Event tracking", summary: "Validate and attribute impressions, clicks, and conversions.", group: "workspace", state: "needs-api" },
  { id: "payments", title: "Payments and invoices", summary: "Review deposits, transactions, invoices, refunds, and adjustments.", group: "advertiser", state: "needs-api" },
  { id: "billing", title: "Billing", summary: "Review campaign spend, billing periods, tax, and adjustments.", group: "advertiser", state: "needs-api" },
  { id: "invoices", title: "Invoices", summary: "View invoice details, downloads, and credit notes.", group: "advertiser", state: "needs-api" },
  { id: "ledger", title: "Ledger history", summary: "Inspect immutable transaction history and reconciliation status.", group: "workspace", state: "needs-api" },
  { id: "reports", title: "Reports and exports", summary: "Build reports for campaigns, sites, games, and earnings.", group: "workspace", state: "needs-api" },
  { id: "moderation", title: "Review center", summary: "Review accounts, inventory, creatives, and landing pages.", group: "platform", state: "needs-api" },
  { id: "fraud", title: "Traffic quality", summary: "Review suspicious signals and disputes with human oversight.", group: "platform", state: "later" },
  { id: "audit", title: "Audit history", summary: "Review administrative, financial, and security activity records.", group: "platform", state: "needs-api" },
  { id: "compliance", title: "Privacy and compliance", summary: "Manage consent, data export, deletion, and retention requests.", group: "platform", state: "needs-api" },
  { id: "support", title: "Support and disputes", summary: "Track help requests, payment disputes, and review appeals.", group: "workspace", state: "later" },
  { id: "admin", title: "Platform administration", summary: "Manage network oversight, account controls, and operations.", group: "platform", state: "needs-api" },
  { id: "onboarding", title: "Onboarding", summary: "Set up an organization and choose advertiser or publisher workflows.", group: "workspace", state: "needs-api" },
  { id: "settings", title: "Workspace settings", summary: "Manage profile, team, security, and notification preferences.", group: "workspace", state: "needs-api" },
];
