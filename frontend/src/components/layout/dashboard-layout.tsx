import { Link, NavLink, Outlet } from "react-router-dom";
import { Activity, BarChart3, BriefcaseBusiness, CircleDollarSign, LayoutDashboard, Settings, ShieldCheck, Store } from "lucide-react";
import { featureCatalog } from "../../features";

const nav = [
  { to: "/dashboard", label: "Overview", icon: LayoutDashboard },
  { to: "/campaigns", label: "Campaigns", icon: BriefcaseBusiness },
  { to: "/inventory", label: "Inventory", icon: Store },
  { to: "/finance", label: "Finance", icon: CircleDollarSign },
  { to: "/analytics", label: "Analytics", icon: BarChart3 },
  { to: "/admin", label: "Review center", icon: ShieldCheck },
  { to: "/settings", label: "Settings", icon: Settings },
];

export function DashboardLayout() {
  return <div className="shell">
    <aside className="sidebar">
      <a className="brand" href="/dashboard"><span className="brand-mark">A</span><span>Ad Network<span className="brand-sub">WORKSPACE</span></span></a>
      <div className="workspace"><span className="workspace-dot" /> Demo workspace <span className="chevron">⌄</span></div>
      <p className="nav-heading">WORKSPACE</p>
      <nav className="navigation">{nav.map(({ to, label, icon: Icon }) => <NavLink key={to} to={to} className={({ isActive }) => isActive ? "nav-link active" : "nav-link"}><Icon size={18} strokeWidth={1.8} />{label}</NavLink>)}</nav>
      <div className="sidebar-bottom"><span className="live-dot" /> Platform foundation <small>{featureCatalog.length} planned areas</small></div>
    </aside>
    <main className="main-area">
      <header className="topbar"><div className="crumb"><Activity size={16} /> Workspace <span>/</span> Console</div><div className="topbar-actions"><span className="api-state"><i /> API features in progress</span><Link className="button button-secondary button-sm" to="/publisher">Publisher Portal</Link><div className="avatar">NW</div></div></header>
      <div className="page-body"><Outlet /></div>
    </main>
  </div>;
}
