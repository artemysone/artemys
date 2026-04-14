import { useEffect, useMemo } from 'react';
import type { RealtimePostgresChangesPayload } from '@supabase/supabase-js';
import type { Like, Comment, Follow } from '@/types/database';
import { supabase } from './supabase';

export type LikePayload = RealtimePostgresChangesPayload<Like>;
export type CommentPayload = RealtimePostgresChangesPayload<Comment>;
export type FollowPayload = RealtimePostgresChangesPayload<Follow>;

type ProjectRealtimeHandlers = {
  onLikeChange?: (payload: LikePayload) => void;
  onCommentChange?: (payload: CommentPayload) => void;
};

type ProfileRealtimeHandlers = {
  onFollowChange?: (payload: FollowPayload) => void;
};

type FeedRealtimeHandlers = ProjectRealtimeHandlers;

function extractProjectId(
  payload: RealtimePostgresChangesPayload<{ project_id?: string }>,
): string | undefined {
  const next = (payload.new ?? {}) as { project_id?: string };
  const prev = (payload.old ?? {}) as { project_id?: string };
  return next.project_id ?? prev.project_id;
}

export function useProjectRealtime(
  projectId: string | null | undefined,
  { onLikeChange, onCommentChange }: ProjectRealtimeHandlers,
) {
  useEffect(() => {
    if (!projectId) return;
    const channel = supabase.channel(`project:${projectId}`);

    if (onLikeChange) {
      channel.on(
        'postgres_changes',
        {
          event: '*',
          schema: 'public',
          table: 'likes',
          filter: `project_id=eq.${projectId}`,
        },
        onLikeChange,
      );
    }

    if (onCommentChange) {
      channel.on(
        'postgres_changes',
        {
          event: '*',
          schema: 'public',
          table: 'comments',
          filter: `project_id=eq.${projectId}`,
        },
        onCommentChange,
      );
    }

    channel.subscribe();

    return () => {
      supabase.removeChannel(channel);
    };
  }, [projectId, onLikeChange, onCommentChange]);
}

export function useProfileRealtime(
  userId: string | null | undefined,
  { onFollowChange }: ProfileRealtimeHandlers,
) {
  useEffect(() => {
    if (!userId || !onFollowChange) return;
    const channel = supabase.channel(`profile:${userId}`);

    channel.on(
      'postgres_changes',
      {
        event: '*',
        schema: 'public',
        table: 'follows',
        filter: `following_id=eq.${userId}`,
      },
      onFollowChange,
    );

    channel.on(
      'postgres_changes',
      {
        event: '*',
        schema: 'public',
        table: 'follows',
        filter: `follower_id=eq.${userId}`,
      },
      onFollowChange,
    );

    channel.subscribe();

    return () => {
      supabase.removeChannel(channel);
    };
  }, [userId, onFollowChange]);
}

// postgres_changes' `in.(...)` filter is unreliable, so we screen events
// client-side against the id set instead.
export function useFeedRealtime(
  projectIds: string[],
  { onLikeChange, onCommentChange }: FeedRealtimeHandlers,
) {
  const key = useMemo(() => [...projectIds].sort().join(','), [projectIds]);

  useEffect(() => {
    if (!key) return;
    const ids = new Set(key.split(','));
    const channel = supabase.channel(`feed:${ids.size}:${hashKey(key)}`);

    if (onLikeChange) {
      channel.on(
        'postgres_changes',
        { event: '*', schema: 'public', table: 'likes' },
        (payload: LikePayload) => {
          const pid = extractProjectId(payload);
          if (pid && ids.has(pid)) onLikeChange(payload);
        },
      );
    }

    if (onCommentChange) {
      channel.on(
        'postgres_changes',
        { event: '*', schema: 'public', table: 'comments' },
        (payload: CommentPayload) => {
          const pid = extractProjectId(payload);
          if (pid && ids.has(pid)) onCommentChange(payload);
        },
      );
    }

    channel.subscribe();

    return () => {
      supabase.removeChannel(channel);
    };
  }, [key, onLikeChange, onCommentChange]);
}

function hashKey(s: string): string {
  let h = 0;
  for (let i = 0; i < s.length; i++) h = ((h << 5) - h + s.charCodeAt(i)) | 0;
  return (h >>> 0).toString(36);
}
