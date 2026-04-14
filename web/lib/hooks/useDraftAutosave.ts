"use client";

import { useEffect, useRef, useState } from "react";

const DEBOUNCE_MS = 500;

type Envelope<T> = {
  data: T;
  savedAt: number;
};

export function useDraftAutosave<T>(
  key: string,
  value: T,
  isDirty: (value: T) => boolean,
) {
  const [savedAt, setSavedAt] = useState<number | null>(null);
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const firstRun = useRef(true);

  useEffect(() => {
    if (firstRun.current) {
      firstRun.current = false;
      return;
    }
    if (timerRef.current) clearTimeout(timerRef.current);

    timerRef.current = setTimeout(() => {
      try {
        if (!isDirty(value)) {
          window.localStorage.removeItem(key);
          setSavedAt(null);
          return;
        }
        const envelope: Envelope<T> = { data: value, savedAt: Date.now() };
        window.localStorage.setItem(key, JSON.stringify(envelope));
        setSavedAt(envelope.savedAt);
      } catch {
        // Quota errors or serialization failures — ignore silently.
      }
    }, DEBOUNCE_MS);

    return () => {
      if (timerRef.current) clearTimeout(timerRef.current);
    };
  }, [key, value, isDirty]);

  const clear = () => {
    try {
      window.localStorage.removeItem(key);
      setSavedAt(null);
    } catch {
      /* noop */
    }
  };

  return { savedAt, clear };
}

export function loadDraft<T>(key: string): { data: T; savedAt: number } | null {
  if (typeof window === "undefined") return null;
  try {
    const raw = window.localStorage.getItem(key);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as Envelope<T>;
    if (typeof parsed?.savedAt !== "number") return null;
    return { data: parsed.data, savedAt: parsed.savedAt };
  } catch {
    return null;
  }
}
