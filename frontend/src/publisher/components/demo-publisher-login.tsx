import { useState, type FormEvent } from "react";
import { adsApi } from "../../lib/ads-api";

export function DemoPublisherLogin() {
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const signedIn = Boolean(sessionStorage.getItem("admesh_demo_token"));

  if (!import.meta.env.PROD) return null;

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setError(null);
    try {
      const session = await adsApi.demoLogin(email.trim(), password);
      sessionStorage.setItem("admesh_demo_token", session.token);
      window.location.reload();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Demo sign-in failed.");
      setBusy(false);
    }
  };

  const signOut = () => {
    sessionStorage.removeItem("admesh_demo_token");
    window.location.reload();
  };

  return signedIn ? (
    <button className="button button-secondary button-sm" type="button" onClick={signOut}>
      Sign out of demo
    </button>
  ) : (
    <form onSubmit={submit} style={{ display: "flex", alignItems: "center", gap: "0.4rem", flexWrap: "wrap" }}>
      <input aria-label="Publisher demo email" type="text" autoComplete="username" placeholder="Demo email" value={email} onChange={(e) => setEmail(e.target.value)} required style={{ width: 145 }} />
      <input aria-label="Publisher demo password" type="password" autoComplete="current-password" placeholder="Demo password" value={password} onChange={(e) => setPassword(e.target.value)} required style={{ width: 145 }} />
      <button className="button button-primary button-sm" type="submit" disabled={busy}>
        {busy ? "Signing in…" : "Demo sign in"}
      </button>
      {error && <span role="alert" style={{ color: "#b91c1c", fontSize: "0.75rem" }}>{error}</span>}
    </form>
  );
}
