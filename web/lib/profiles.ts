import { cache } from "react";
import { createClient } from "@/lib/supabase/server";
import { normalizeHandle } from "@/lib/validation";

export type PublicProfile = {
  id: string;
  name: string;
  handle: string;
  avatar_url: string | null;
  bio: string;
  project_count: number;
  follower_count: number;
  following_count: number;
};

export type PublicProject = {
  id: string;
  title: string;
  description: string;
  media_url: string | null;
  media_type: "image" | "video";
  media_format: "video" | "gallery";
  thumbnail_url: string | null;
  created_at: string;
};

export const getPublicProfile = cache(async function getPublicProfile(
  handle: string,
): Promise<PublicProfile | null> {
  const normalized = normalizeHandle(handle);
  if (!normalized) return null;

  const supabase = createClient();

  const { data: profile, error } = await supabase
    .from("profiles")
    .select("id, name, handle, avatar_url, bio")
    .eq("handle", normalized)
    .maybeSingle();
  if (error) throw error;
  if (!profile) return null;

  const [projects, followers, following] = await Promise.all([
    supabase
      .from("projects")
      .select("id", { count: "exact", head: true })
      .eq("user_id", profile.id),
    supabase
      .from("follows")
      .select("follower_id", { count: "exact", head: true })
      .eq("following_id", profile.id),
    supabase
      .from("follows")
      .select("following_id", { count: "exact", head: true })
      .eq("follower_id", profile.id),
  ]);
  if (projects.error) throw projects.error;
  if (followers.error) throw followers.error;
  if (following.error) throw following.error;

  return {
    ...profile,
    project_count: projects.count ?? 0,
    follower_count: followers.count ?? 0,
    following_count: following.count ?? 0,
  };
});

export async function getPublicProjectsByUser(
  userId: string,
): Promise<PublicProject[]> {
  const supabase = createClient();
  const { data, error } = await supabase
    .from("projects")
    .select(
      "id, title, description, media_url, media_type, media_format, thumbnail_url, created_at",
    )
    .eq("user_id", userId)
    .order("created_at", { ascending: false });
  if (error) throw error;
  return (data ?? []) as PublicProject[];
}

export async function getViewerFollowState(
  viewerId: string,
  targetId: string,
): Promise<boolean> {
  const supabase = createClient();
  const { data, error } = await supabase
    .from("follows")
    .select("follower_id")
    .eq("follower_id", viewerId)
    .eq("following_id", targetId)
    .maybeSingle();
  if (error) return false;
  return !!data;
}
