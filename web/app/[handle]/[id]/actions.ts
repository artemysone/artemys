"use server";

import { revalidatePath } from "next/cache";
import { createClient } from "@/lib/supabase/server";

type AuthRedirect = { ok: false; needsAuth: true; redirect: string };
type ErrorResult = { ok: false; error: string };

export type LikeResult =
  | { ok: true; liked: boolean }
  | AuthRedirect
  | ErrorResult;

function authRedirect(handle: string, id: string): AuthRedirect {
  return {
    ok: false,
    needsAuth: true,
    redirect: `/signup?redirect=/${encodeURIComponent(handle)}/${encodeURIComponent(id)}`,
  };
}

export async function toggleLike(
  handle: string,
  projectId: string,
): Promise<LikeResult> {
  const supabase = createClient();
  const {
    data: { user },
  } = await supabase.auth.getUser();
  if (!user) return authRedirect(handle, projectId);

  const { data: existing, error: existingError } = await supabase
    .from("likes")
    .select("user_id")
    .eq("user_id", user.id)
    .eq("project_id", projectId)
    .maybeSingle();
  if (existingError) return { ok: false, error: existingError.message };

  if (existing) {
    const { error } = await supabase
      .from("likes")
      .delete()
      .eq("user_id", user.id)
      .eq("project_id", projectId);
    if (error) return { ok: false, error: error.message };
    revalidatePath(`/${handle}/${projectId}`);
    return { ok: true, liked: false };
  }

  const { error } = await supabase
    .from("likes")
    .insert({ user_id: user.id, project_id: projectId });
  if (error) return { ok: false, error: error.message };
  revalidatePath(`/${handle}/${projectId}`);
  return { ok: true, liked: true };
}

export type CommentResult =
  | { ok: true }
  | AuthRedirect
  | ErrorResult;

const MAX_COMMENT_LENGTH = 500;

export async function addComment(
  handle: string,
  projectId: string,
  rawText: string,
): Promise<CommentResult> {
  const text = rawText.trim();
  if (!text) return { ok: false, error: "Comment can't be empty." };
  if (text.length > MAX_COMMENT_LENGTH)
    return {
      ok: false,
      error: `Comment must be under ${MAX_COMMENT_LENGTH} characters.`,
    };

  const supabase = createClient();
  const {
    data: { user },
  } = await supabase.auth.getUser();
  if (!user) return authRedirect(handle, projectId);

  const { error } = await supabase
    .from("comments")
    .insert({ user_id: user.id, project_id: projectId, text });
  if (error) return { ok: false, error: error.message };

  revalidatePath(`/${handle}/${projectId}`);
  return { ok: true };
}

export async function deleteComment(
  handle: string,
  projectId: string,
  commentId: string,
): Promise<{ ok: boolean; error?: string }> {
  const supabase = createClient();
  const {
    data: { user },
  } = await supabase.auth.getUser();
  if (!user) return { ok: false, error: "Not signed in." };

  const { error } = await supabase
    .from("comments")
    .delete()
    .eq("id", commentId)
    .eq("user_id", user.id);
  if (error) return { ok: false, error: error.message };

  revalidatePath(`/${handle}/${projectId}`);
  return { ok: true };
}
