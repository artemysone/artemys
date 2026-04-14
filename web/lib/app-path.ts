import { createClient } from "@/lib/supabase/server";

export async function getUserHandle(userId: string): Promise<string | null> {
  const supabase = createClient();
  const { data: profile } = await supabase
    .from("profiles")
    .select("handle")
    .eq("id", userId)
    .maybeSingle();

  if (profile?.handle) {
    return profile.handle;
  }

  return null;
}

export async function getUserAppPath(userId: string): Promise<string> {
  const handle = await getUserHandle(userId);
  return handle ? "/feed" : "/onboarding/avatar";
}

export async function getUserProfilePath(userId: string): Promise<string> {
  const handle = await getUserHandle(userId);
  return handle ? `/${handle}` : "/onboarding/avatar";
}

export type ViewerIdentity = {
  name: string;
  avatarUrl: string | null;
};

export async function getViewerIdentity(
  userId: string,
): Promise<ViewerIdentity> {
  const supabase = createClient();
  const { data } = await supabase
    .from("profiles")
    .select("name, avatar_url")
    .eq("id", userId)
    .maybeSingle();

  return {
    name: data?.name ?? "Profile",
    avatarUrl: data?.avatar_url ?? null,
  };
}
