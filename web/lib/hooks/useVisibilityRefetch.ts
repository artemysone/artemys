"use client";

import { useEffect, useRef } from "react";
import { useRouter } from "next/navigation";

const HIDDEN_THRESHOLD_MS = 10_000;
const DEBOUNCE_MS = 500;

export function useVisibilityRefetch() {
  const router = useRouter();

  const hiddenAtRef = useRef<number | null>(null);
  const lastRefreshRef = useRef<number>(0);

  useEffect(() => {
    if (typeof document === "undefined") return;

    const onVisibilityChange = () => {
      if (document.visibilityState === "hidden") {
        if (hiddenAtRef.current === null) {
          hiddenAtRef.current = Date.now();
        }
        return;
      }

      const hiddenAt = hiddenAtRef.current;
      hiddenAtRef.current = null;
      if (hiddenAt === null) return;

      const hiddenFor = Date.now() - hiddenAt;
      if (hiddenFor < HIDDEN_THRESHOLD_MS) return;

      const sinceLastRefresh = Date.now() - lastRefreshRef.current;
      if (sinceLastRefresh < DEBOUNCE_MS) return;

      lastRefreshRef.current = Date.now();
      router.refresh();
    };

    document.addEventListener("visibilitychange", onVisibilityChange);
    return () => {
      document.removeEventListener("visibilitychange", onVisibilityChange);
    };
  }, [router]);
}
