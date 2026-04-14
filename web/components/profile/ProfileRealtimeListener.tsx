"use client";

import { useCallback, useRef } from "react";
import { useRouter } from "next/navigation";
import { useProfileRealtime } from "@/lib/supabase/realtime";
import { useVisibilityRefetch } from "@/lib/hooks/useVisibilityRefetch";

const REFRESH_DEBOUNCE_MS = 750;

type Props = {
  userId: string;
};

export function ProfileRealtimeListener({ userId }: Props) {
  const router = useRouter();
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const refresh = useCallback(() => {
    if (timerRef.current) clearTimeout(timerRef.current);
    timerRef.current = setTimeout(() => {
      timerRef.current = null;
      router.refresh();
    }, REFRESH_DEBOUNCE_MS);
  }, [router]);

  useProfileRealtime(userId, { onFollowChange: refresh });
  useVisibilityRefetch();

  return null;
}
