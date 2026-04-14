"use server";

import { revalidatePath } from "next/cache";
import { createClient } from "@/lib/supabase/server";

export type FollowResult =
  | { ok: true; isFollowing: boolean }
  | { ok: false; needsAuth: true; redirect: string }
  | { ok: false; error: string };

export async function toggleFollow(
  targetHandle: string,
): Promise<FollowResult> {
  const supabase = createClient();

  const {
    data: { user },
  } = await supabase.auth.getUser();
  if (!user) {
    return {
      ok: false,
      needsAuth: true,
      redirect: `/signup?redirect=/${encodeURIComponent(targetHandle)}`,
    };
  }

  const { data: target, error: targetError } = await supabase
    .from("profiles")
    .select("id")
    .eq("handle", targetHandle)
    .maybeSingle();
  if (targetError) return { ok: false, error: targetError.message };
  if (!target) return { ok: false, error: "Profile not found." };
  if (target.id === user.id)
    return { ok: false, error: "You can't follow yourself." };

  const { data: existing, error: existingError } = await supabase
    .from("follows")
    .select("follower_id")
    .eq("follower_id", user.id)
    .eq("following_id", target.id)
    .maybeSingle();
  if (existingError) return { ok: false, error: existingError.message };

  if (existing) {
    const { error } = await supabase
      .from("follows")
      .delete()
      .eq("follower_id", user.id)
      .eq("following_id", target.id);
    if (error) return { ok: false, error: error.message };
    revalidatePath(`/${targetHandle}`);
    return { ok: true, isFollowing: false };
  }

  const { error } = await supabase
    .from("follows")
    .insert({ follower_id: user.id, following_id: target.id });
  if (error) return { ok: false, error: error.message };
  revalidatePath(`/${targetHandle}`);
  return { ok: true, isFollowing: true };
}
