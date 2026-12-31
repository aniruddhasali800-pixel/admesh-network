import { Link } from "react-router-dom";
export function NotFoundPage() { return <main className="not-found"><p className="eyebrow">404</p><h1>That page is not here yet.</h1><p>Check the address or return to your workspace.</p><Link className="button button-primary" to="/dashboard">Go to overview</Link></main>; }
