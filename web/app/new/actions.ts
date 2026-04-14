"use server";

import { createClient } from "@/lib/supabase/server";

export type CreateShellInput = {
  title: string;
  description: string;
  mediaFormat: "video" | "gallery";
  demoUrl: string;
  repoUrl: string;
  techStack: string[];
  tagIds: string[];
  collaborators: { user_id: string; role: string }[];
};

export type AttachMediaInput = {
  projectId: string;
  mediaUrl: string;
  mediaType: "image" | "video";
  thumbnailUrl: string | null;
  items: {
    mediaUrl: string;
    mediaType: "image" | "video";
    thumbnailUrl: string | null;
    sortOrder: number;
  }[];
};

export async function createProjectShell(
  input: CreateShellInput,
): Promise<{ projectId: string } | { error: string }> {
  const supabase = createClient();
  const {
    data: { user },
  } = await supabase.auth.getUser();
  if (!user) return { error: "Sign in to post a project." };

  const title = input.title.trim();
  if (!title) return { error: "Title is required." };

  const { data, error } = await supabase.rpc("create_project_with_relations", {
    p_title: title,
    p_description: input.description.trim(),
    p_media_url: null,
    p_media_type: input.mediaFormat === "video" ? "video" : "image",
    p_media_format: input.mediaFormat,
    p_thumbnail_url: null,
    p_demo_url: input.demoUrl.trim() || null,
    p_repo_url: input.repoUrl.trim() || null,
    p_tech_stack: dedupeTrim(input.techStack),
    p_tag_ids: input.tagIds,
    p_collaborators: input.collaborators,
  });
  if (error) return { error: error.message };
  const project = data as { id: string } | null;
  if (!project) return { error: "Project creation returned no data." };
  return { projectId: project.id };
}

export async function finalizeProjectMedia(
  input: AttachMediaInput,
): Promise<{ ok: true } | { error: string }> {
  const supabase = createClient();
  const {
    data: { user },
  } = await supabase.auth.getUser();
  if (!user) return { error: "Sign in required." };

  const { error: updateError } = await supabase
    .from("projects")
    .update({
      media_url: input.mediaUrl,
      media_type: input.mediaType,
      thumbnail_url: input.thumbnailUrl,
    })
    .eq("id", input.projectId);
  if (updateError) return { error: updateError.message };

  if (input.items.length > 0) {
    const { error: mediaError } = await supabase.from("project_media").insert(
      input.items.map((item) => ({
        project_id: input.projectId,
        media_url: item.mediaUrl,
        media_type: item.mediaType,
        thumbnail_url: item.thumbnailUrl,
        sort_order: item.sortOrder,
      })),
    );
    if (mediaError) return { error: mediaError.message };
  }

  return { ok: true };
}

export async function rollbackProject(projectId: string): Promise<void> {
  const supabase = createClient();
  const {
    data: { user },
  } = await supabase.auth.getUser();
  if (!user) return;
  await supabase
    .from("projects")
    .delete()
    .eq("id", projectId)
    .eq("user_id", user.id);
}

function dedupeTrim(values: string[]): string[] {
  return Array.from(
    new Set(values.map((v) => v.trim()).filter((v) => v.length > 0)),
  );
}
