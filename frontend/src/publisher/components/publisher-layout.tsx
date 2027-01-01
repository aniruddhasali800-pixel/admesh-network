import {
  Activity,
  ArrowLeftRight,
  BarChart3,
  CircleDollarSign,
  Code2,
  Globe,
  KeyRound,
  Landmark,
  LayoutDashboard,
  LayoutGrid,
  PlusCircle,
  Settings,
  ShieldCheck,
} from "lucide-react";
import { Link, NavLink, Outlet } from "react-router-dom";
import { useBackendHealth } from "../api";
import { DemoPublisherLogin } from "./demo-publisher-login";

const publisherNav = [
  { to: "/publisher", label: "Overview", icon: LayoutDashboard, end: true },
  { to: "/publisher/websites", label: "My Websites", icon: Globe, end: true },
  { to: "/publisher/websites/new", label: "Add Website", icon: PlusCircle, end: true },
  { to: "/publisher/verification", label: "Domain Verification", icon: ShieldCheck, end: true },
  { to: "/publisher/placements", label: "Ad Placements", icon: LayoutGrid, end: true },
  { to: "/publisher/integrations", label: "Website Integration", icon: Code2, end: true },
  { to: "/publisher/api-keys", label: "API Keys", icon: KeyRound, end: true },
  { to: "/publisher/analytics", label: "Analytics", icon: BarChart3, end: true },
  { to: "/publisher/earnings", label: "Earnings", icon: CircleDollarSign, end: true },
  { to: "/publisher/payouts", label: "Payouts", icon: Landmark, end: true },
  { to: "/publisher/settings", label: "Settings", icon: Settings, end: true },
];

export function PublisherLayout() {
  const health = useBackendHealth();

  const statusText = health.isLoading
    ? "Checking API..."
    : health.isSuccess
      ? `API ${health.data.status}`
      : "Frontend preview";

  return (
    <div className="shell">
      <aside className="sidebar">
        <Link className="brand" to="/publisher">
          <span className="brand-mark">N</span>
          <span>
            Northstar
            <span className="brand-sub">PUBLISHER PORTAL</span>
          </span>
        </Link>

        <Link className="pub-switcher" to="/dashboard" title="Switch to Business / Advertiser console">
          <span>
            <span className="workspace-dot" style={{ display: "inline-block", marginRight: 7 }} />
            Publisher Account
          </span>
          <ArrowLeftRight size={13} />
        </Link>

        <p className="nav-heading">PUBLISHER</p>
        <nav className="navigation" aria-label="Publisher navigation">
          {publisherNav.map(({ to, label, icon: Icon, end }) => (
            <NavLink
              key={to}
              to={to}
              end={end}
              className={({ isActive }) => (isActive ? "nav-link active" : "nav-link")}
            >
              <Icon size={17} strokeWidth={1.8} />
              {label}
            </NavLink>
          ))}
        </nav>

        <div className="sidebar-bottom">
          <span className="live-dot" />
          Website Owner UI
          <small>Separate from Advertiser</small>
        </div>
      </aside>

      <main className="main-area">
        <header className="topbar">
          <div className="crumb">
            <Activity size={16} /> Publisher <span>/</span> Website Owner Console
          </div>
          <div className="topbar-actions">
            <DemoPublisherLogin />
            <span className="api-state">
              <i style={{ background: health.isSuccess ? "#10b981" : "#f2b65e" }} />
              {statusText}
            </span>
            <Link className="button button-secondary button-sm" to="/dashboard">
              Advertiser Console
            </Link>
            <div className="avatar" title="Publisher Workspace">
              PB
            </div>
          </div>
        </header>

        <div className="page-body">
          <Outlet />
        </div>
      </main>
    </div>
  );
}
