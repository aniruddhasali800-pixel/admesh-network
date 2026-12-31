import { KeyRound, ServerCog, UsersRound } from "lucide-react";
import { PageHeading } from "../components/ui/page-heading";

const items = [
  { icon: KeyRound, title: "Sign-in provider", body: "Clerk handles identity and sign-in. Add the public Clerk publishable key to the local frontend environment." },
  { icon: ServerCog, title: "Backend connection", body: `API base URL: ${import.meta.env.VITE_API_BASE_URL || "same-origin / proxied in Vite"}` },
  { icon: UsersRound, title: "Organization access", body: "Organization membership and permissions must be confirmed by the backend on each protected operation." },
];

export function SettingsPage() { return <><PageHeading eyebrow="WORKSPACE" title="Settings" description="Application setup and access controls for the workspace." /><div className="settings-list">{items.map(({ icon: Icon, title, body }) => <article className="settings-row" key={title}><div className="settings-icon"><Icon size={19} /></div><div><h2>{title}</h2><p>{body}</p></div><span className="status-chip planned">Setup</span></article>)}</div></>; }
