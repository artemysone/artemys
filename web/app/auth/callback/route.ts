import { type EmailOtpType } from "@supabase/supabase-js";
import { NextResponse } from "next/server";
import { getUserAppPath } from "@/lib/app-path";
import { createClient } from "@/lib/supabase/server";

function getSafeNext(value: string | null) {
  if (!value || !value.startsWith("/")) return "/";
  return value;
}

export async function GET(request: Request) {
  const url = new URL(request.url);
  const code = url.searchParams.get("code");
  const tokenHash = url.searchParams.get("token_hash");
  const type = url.searchParams.get("type") as EmailOtpType | null;
  const next = getSafeNext(url.searchParams.get("next"));
  const supabase = createClient();

  const buildRedirect = async (userId?: string) => {
    if (next !== "/") {
      return new URL(next, url.origin);
    }

    if (!userId) {
      return new URL("/", url.origin);
    }

    return new URL(await getUserAppPath(userId), url.origin);
  };

  if (code) {
    const { data, error } = await supabase.auth.exchangeCodeForSession(code);

    if (!error) {
      return NextResponse.redirect(await buildRedirect(data.user?.id));
    }
  }

  if (tokenHash && type) {
    const { data, error } = await supabase.auth.verifyOtp({
      token_hash: tokenHash,
      type,
    });

    if (!error) {
      return NextResponse.redirect(await buildRedirect(data.user?.id));
    }
  }

  const loginUrl = new URL("/login", url.origin);
  loginUrl.searchParams.set("error", "That sign-in link is invalid or has expired.");
  return NextResponse.redirect(loginUrl);
}
