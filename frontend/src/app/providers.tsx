import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { ClerkProvider } from "@clerk/clerk-react";
import type { PropsWithChildren } from "react";

const queryClient = new QueryClient({
  defaultOptions: { queries: { staleTime: 30_000, retry: 1, refetchOnWindowFocus: false } },
});
const clerkKey = import.meta.env.VITE_CLERK_PUBLISHABLE_KEY;

export function AppProviders({ children }: PropsWithChildren) {
  const content = <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>;
  return clerkKey ? <ClerkProvider publishableKey={clerkKey}>{content}</ClerkProvider> : content;
}
