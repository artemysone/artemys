import { createClient } from "@/lib/supabase/server";

export type ExploreTag = {
  id: string;
  name: string;
};

export type ExploreProfile = {
  id: string;
  name: string;
  handle: string;
  avatar_url: string | null;
  bio: string;
};

export type ExploreProject = {
  id: string;
  title: string;
  description: string;
  media_url: string | null;
  media_type: "image" | "video";
  media_format: "video" | "gallery";
  thumbnail_url: string | null;
  created_at: string;
  profiles: {
    id: string;
    name: string;
    handle: string;
    avatar_url: string | null;
  };
};

const PROJECT_SELECT = `
  id,
  title,
  description,
  media_url,
  media_type,
  media_format,
  thumbnail_url,
  created_at,
  profiles!projects_user_id_fkey(id, name, handle, avatar_url)
`;

function toLikePattern(query: string) {
  return `%${query.trim().replaceAll(",", " ").replaceAll("%", "")}%`;
}

export async function getTags(): Promise<ExploreTag[]> {
  const supabase = createClient();
  const { data, error } = await supabase
    .from("tags")
    .select("id, name")
    .order("name", { ascending: true });
  if (error) throw error;
  return (data ?? []) as ExploreTag[];
}

export async function getExploreProjects(limit = 12): Promise<ExploreProject[]> {
  const supabase = createClient();
  const { data, error } = await supabase
    .from("projects")
    .select(PROJECT_SELECT)
    .order("created_at", { ascending: false })
    .limit(limit)
    .returns<ExploreProject[]>();
  if (error) throw error;
  return data ?? [];
}

export async function getProjectsByCategory(
  tagId: string,
  limit = 12,
): Promise<ExploreProject[]> {
  const supabase = createClient();
  const { data, error } = await supabase
    .from("projects")
    .select(`${PROJECT_SELECT}, project_tags!inner(tag_id)`)
    .eq("project_tags.tag_id", tagId)
    .order("created_at", { ascending: false })
    .limit(limit)
    .returns<ExploreProject[]>();
  if (error) throw error;
  return data ?? [];
}

export async function searchProfiles(
  query: string,
  limit = 8,
): Promise<ExploreProfile[]> {
  const supabase = createClient();
  const pattern = toLikePattern(query);
  const { data, error } = await supabase
    .from("profiles")
    .select("id, name, handle, avatar_url, bio")
    .or(`handle.ilike.${pattern},name.ilike.${pattern},bio.ilike.${pattern}`)
    .order("created_at", { ascending: false })
    .limit(limit);
  if (error) throw error;
  return (data ?? []) as ExploreProfile[];
}

export async function searchProjects(
  query: string,
  limit = 8,
): Promise<ExploreProject[]> {
  const supabase = createClient();
  const pattern = toLikePattern(query);
  const { data, error } = await supabase
    .from("projects")
    .select(PROJECT_SELECT)
    .or(`title.ilike.${pattern},description.ilike.${pattern}`)
    .order("created_at", { ascending: false })
    .limit(limit)
    .returns<ExploreProject[]>();
  if (error) throw error;
  return data ?? [];
}
