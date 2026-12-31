import { SignIn, SignUp } from "@clerk/clerk-react";
import { Link, useLocation } from "react-router-dom";
import { AuthFrame } from "../app/auth-layout";

export function AuthPage() {
  const isSignUp = useLocation().pathname.startsWith("/sign-up");
  const clerkKey = import.meta.env.VITE_CLERK_PUBLISHABLE_KEY;
  return <AuthFrame>{clerkKey ? (isSignUp ? <SignUp routing="path" path="/sign-up" signInUrl="/sign-in" /> : <SignIn routing="path" path="/sign-in" signUpUrl="/sign-up" />) : <><p className="eyebrow">ACCOUNT ACCESS</p><h1>Connect Clerk to enable sign in.</h1><p className="page-description">Set the frontend Clerk publishable key in `.env.local`. Authentication emails and identity stay with Clerk.</p></>}<p className="auth-switch">{isSignUp ? "Already have an account?" : "New to the network?"} <Link to={isSignUp ? "/sign-in" : "/sign-up"}>{isSignUp ? "Sign in" : "Create account"}</Link></p></AuthFrame>;
}
