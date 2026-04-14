"use server";

import { headers } from "next/headers";
import { redirect } from "next/navigation";
import { createClient } from "@/lib/supabase/server";
import {
  HANDLE_RULE_MESSAGE,
  hasMinimumHandleLength,
  isEmailValid,
  isHandleValid,
  normalizeHandle,
} from "@/lib/validation";

export type AuthState = { error?: string; info?: string };

function getSafeNext(value: FormDataEntryValue | null, fallback: string) {
  const next = String(value ?? "").trim();
  if (!next.startsWith("/")) return fallback;
  return next;
}

function getBaseUrl() {
  const headerStore = headers();
  const origin = headerStore.get("origin");
  if (origin) return origin;

  const host = headerStore.get("x-forwarded-host") ?? headerStore.get("host");
  if (!host) return "http://localhost:3000";

  const protocol = headerStore.get("x-forwarded-proto") ??
    (host.includes("localhost") ? "http" : "https");
  return `${protocol}://${host}`;
}

function getEmailRedirectTo(next: string) {
  const url = new URL("/auth/callback", getBaseUrl());
  url.searchParams.set("next", next);
  return url.toString();
}

export async function signUp(
  _prev: AuthState,
  formData: FormData,
): Promise<AuthState> {
  const redirectPath = getSafeNext(
    formData.get("redirect"),
    "/onboarding/avatar",
  );
  const email = String(formData.get("email") ?? "").trim();
  const name = String(formData.get("name") ?? "").trim();
  const rawHandle = String(formData.get("handle") ?? "");
  const handle = normalizeHandle(rawHandle);
  const bio = String(formData.get("bio") ?? "").trim();

  if (!isEmailValid(email)) return { error: "Enter a valid email address." };
  if (!name) return { error: "Name is required." };
  if (!hasMinimumHandleLength(handle) || !isHandleValid(handle))
    return { error: HANDLE_RULE_MESSAGE };

  const supabase = createClient();

  const { count, error: checkError } = await supabase
    .from("profiles")
    .select("id", { count: "exact", head: true })
    .eq("handle", handle);
  if (checkError) return { error: checkError.message };
  if ((count ?? 0) > 0) return { error: "That handle is already taken." };

  const { error } = await supabase.auth.signInWithOtp({
    email,
    options: {
      shouldCreateUser: true,
      data: { name, handle, bio },
      emailRedirectTo: getEmailRedirectTo(redirectPath),
    },
  });
  if (error) return { error: error.message };

  return {
    info: "Check your email for the sign-in link to finish creating your account.",
  };
}

export async function signIn(
  _prev: AuthState,
  formData: FormData,
): Promise<AuthState> {
  const redirectPath = getSafeNext(formData.get("redirect"), "/");
  const email = String(formData.get("email") ?? "").trim();

  if (!isEmailValid(email))
    return { error: "Enter a valid email address." };

  const supabase = createClient();
  const { error } = await supabase.auth.signInWithOtp({
    email,
    options: {
      shouldCreateUser: false,
      emailRedirectTo: getEmailRedirectTo(redirectPath),
    },
  });
  if (error) return { error: error.message };

  return { info: "Check your email for the sign-in link." };
}

export async function signOut() {
  const supabase = createClient();
  await supabase.auth.signOut();
  redirect("/login");
}
