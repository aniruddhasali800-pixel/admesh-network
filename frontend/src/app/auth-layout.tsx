import { SignedIn, SignedOut } from "@clerk/clerk-react";
import { Navigate } from "react-router-dom";
import type { PropsWithChildren } from "react";
import { DashboardLayout } from "../components/layout/dashboard-layout";
import { PublisherLayout } from "../publisher/components/publisher-layout";
import { PublisherStoreProvider } from "../publisher/store";

const clerkKey = import.meta.env.VITE_CLERK_PUBLISHABLE_KEY;

export function ProtectedLayout() {
  const workspace = <DashboardLayout />;
  if (!clerkKey) return workspace; // Local layout preview only. Backend authorization remains mandatory.
  return <><SignedIn>{workspace}</SignedIn><SignedOut><Navigate to="/sign-in" replace /></SignedOut></>;
}

export function PublisherProtectedLayout() {
  const workspace = (
    <PublisherStoreProvider>
      <PublisherLayout />
    </PublisherStoreProvider>
  );
  if (!clerkKey) return workspace; // Local layout preview only. Backend authorization remains mandatory.
  return <><SignedIn>{workspace}</SignedIn><SignedOut><Navigate to="/sign-in" replace /></SignedOut></>;
}

export function AuthFrame({ children }: PropsWithChildren) {
  return <main className="auth-frame"><a className="brand auth-brand" href="/dashboard"><span className="brand-mark">A</span><span>Ad Network<span className="brand-sub">WORKSPACE</span></span></a><section className="auth-card">{children}</section><p className="auth-note">Access is checked by the backend for every protected action.</p></main>;
}
