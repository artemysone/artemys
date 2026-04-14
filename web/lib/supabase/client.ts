import { createBrowserClient } from '@supabase/ssr';

/**
 * Supabase client for Client Components. Safe to call in React components
 * rendered in the browser — session state is persisted to cookies by `@supabase/ssr`.
 */
export function createClient() {
  return createBrowserClient(
    process.env.NEXT_PUBLIC_SUPABASE_URL!,
    process.env.NEXT_PUBLIC_SUPABASE_ANON_KEY!,
  );
}
