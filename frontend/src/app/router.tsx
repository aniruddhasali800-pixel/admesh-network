import { createBrowserRouter, Navigate, RouterProvider } from "react-router-dom";
import { ProtectedLayout, PublisherProtectedLayout } from "./auth-layout";
import { AuthPage } from "../pages/auth-page";
import { DashboardPage } from "../pages/dashboard-page";
import { CampaignsPage } from "../pages/campaigns-page";
import { InventoryPage } from "../pages/inventory-page";
import { FinancePage } from "../pages/finance-page";
import { AnalyticsPage } from "../pages/analytics-page";
import { AdminPage } from "../pages/admin-page";
import { SettingsPage } from "../pages/settings-page";
import { NotFoundPage } from "../pages/not-found-page";
import { FeatureModulePage } from "../features/shared/feature-module-page";
import { PublisherOverviewPage } from "../publisher/pages/overview-page";
import { PublisherWebsitesPage } from "../publisher/pages/websites-page";
import { PublisherAddWebsitePage } from "../publisher/pages/add-website-page";
import { PublisherVerificationPage } from "../publisher/pages/domain-verification-page";
import { PublisherIntegrationsPage } from "../publisher/pages/website-integration-page";
import { PublisherApiKeysPage } from "../publisher/pages/api-keys-page";
import { PublisherPlacementsPage } from "../publisher/pages/placements-page";
import { PublisherAnalyticsPage } from "../publisher/pages/analytics-page";
import { PublisherEarningsPage } from "../publisher/pages/earnings-page";
import { PublisherPayoutsPage } from "../publisher/pages/payouts-page";
import { PublisherSettingsPage } from "../publisher/pages/settings-page";

const router = createBrowserRouter([
  { path: "/", element: <Navigate to="/dashboard" replace /> },
  { path: "/sign-in/*", element: <AuthPage /> },
  { path: "/sign-up/*", element: <AuthPage /> },
  {
    path: "/publisher",
    element: <PublisherProtectedLayout />,
    children: [
      { index: true, element: <PublisherOverviewPage /> },
      { path: "websites", element: <PublisherWebsitesPage /> },
      { path: "websites/new", element: <PublisherAddWebsitePage /> },
      { path: "verification", element: <PublisherVerificationPage /> },
      { path: "placements", element: <PublisherPlacementsPage /> },
      { path: "integrations", element: <PublisherIntegrationsPage /> },
      { path: "api-keys", element: <PublisherApiKeysPage /> },
      { path: "analytics", element: <PublisherAnalyticsPage /> },
      { path: "earnings", element: <PublisherEarningsPage /> },
      { path: "payouts", element: <PublisherPayoutsPage /> },
      { path: "settings", element: <PublisherSettingsPage /> },
    ],
  },
  {
    path: "/",
    element: <ProtectedLayout />,
    children: [
      { path: "dashboard", element: <DashboardPage /> },
      { path: "campaigns/*", element: <CampaignsPage /> },
      { path: "inventory/*", element: <InventoryPage /> },
      { path: "finance/*", element: <FinancePage /> },
      { path: "analytics/*", element: <AnalyticsPage /> },
      { path: "admin/*", element: <AdminPage /> },
      { path: "settings/*", element: <SettingsPage /> },
      { path: "features/:featureId", element: <FeatureModulePage /> },
    ],
  },
  { path: "*", element: <NotFoundPage /> },
]);

export function AppRouter() { return <RouterProvider router={router} />; }
