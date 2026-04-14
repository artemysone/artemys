import { createClient } from "@/lib/supabase/server";

export type FeedAuthor = {
  id: string;
  name: string;
  handle: string;
  avatar_url: string | null;
};

export type FeedProject = {
  id: string;
  user_id: string;
  title: string;
  description: string;
  media_url: string | null;
  media_type: "image" | "video";
  media_format: "video" | "gallery";
  thumbnail_url: string | null;
  created_at: string;
  profiles: FeedAuthor;
  like_count: number;
  comment_count: number;
};

type RawFeedProject = Omit<FeedProject, "like_count" | "comment_count">;

const FEED_SELECT = `
  id,
  user_id,
  title,
  description,
  media_url,
  media_type,
  media_format,
  thumbnail_url,
  created_at,
  profiles!projects_user_id_fkey(id, name, handle, avatar_url)
`;

async function enrichProjects(
  projects: RawFeedProject[],
): Promise<FeedProject[]> {
  if (projects.length === 0) return [];

  const supabase = createClient();
  const projectIds = projects.map((project) => project.id);

  const [likes, comments] = await Promise.all([
    supabase.from("likes").select("project_id").in("project_id", projectIds),
    supabase.from("comments").select("project_id").in("project_id", projectIds),
  ]);

  if (likes.error) throw likes.error;
  if (comments.error) throw comments.error;

  const likeCounts = new Map<string, number>();
  const commentCounts = new Map<string, number>();

  for (const row of likes.data ?? []) {
    likeCounts.set(row.project_id, (likeCounts.get(row.project_id) ?? 0) + 1);
  }

  for (const row of comments.data ?? []) {
    commentCounts.set(
      row.project_id,
      (commentCounts.get(row.project_id) ?? 0) + 1,
    );
  }

  return projects.map((project) => ({
    ...project,
    like_count: likeCounts.get(project.id) ?? 0,
    comment_count: commentCounts.get(project.id) ?? 0,
  }));
}

export async function getFeedForUser(
  userId: string,
  limit = 12,
): Promise<{ items: FeedProject[]; isDiscover: boolean }> {
  const supabase = createClient();

  const { data: follows, error: followError } = await supabase
    .from("follows")
    .select("following_id")
    .eq("follower_id", userId);
  if (followError) throw followError;

  const followingIds = new Set([
    userId,
    ...(follows ?? []).map((row) => row.following_id),
  ]);

  const { data: feedProjects, error: feedError } = await supabase
    .from("projects")
    .select(FEED_SELECT)
    .in("user_id", [...followingIds])
    .order("created_at", { ascending: false })
    .limit(limit)
    .returns<RawFeedProject[]>();
  if (feedError) throw feedError;

  if ((feedProjects ?? []).length > 0) {
    return {
      items: await enrichProjects(feedProjects ?? []),
      isDiscover: false,
    };
  }

  const { data: discoverProjects, error: discoverError } = await supabase
    .from("projects")
    .select(FEED_SELECT)
    .neq("user_id", userId)
    .order("created_at", { ascending: false })
    .limit(limit)
    .returns<RawFeedProject[]>();
  if (discoverError) throw discoverError;

  return {
    items: await enrichProjects(discoverProjects ?? []),
    isDiscover: true,
  };
}
