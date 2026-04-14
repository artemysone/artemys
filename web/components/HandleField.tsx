"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import { Field, TextField } from "./Field";
import {
  HANDLE_RULE_MESSAGE,
  MAX_HANDLE_LENGTH,
  hasMinimumHandleLength,
  isHandleValid,
  normalizeHandle,
} from "@/lib/validation";

const DEBOUNCE_MS = 500;

export type HandleStatus = "idle" | "checking" | "available" | "taken" | "invalid";

type Props = {
  value: string;
  onChange: (next: string, status: HandleStatus) => void;
  checkAvailable: (handle: string) => Promise<boolean>;
  autoFocus?: boolean;
};

export function HandleField({ value, onChange, checkAvailable, autoFocus }: Props) {
  const [status, setStatus] = useState<HandleStatus>("idle");
  const debounceRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const requestIdRef = useRef(0);

  const runCheck = useCallback(
    (next: string) => {
      if (debounceRef.current) clearTimeout(debounceRef.current);

      if (!next) {
        setStatus("idle");
        onChange(next, "idle");
        return;
      }
      if (!hasMinimumHandleLength(next) || !isHandleValid(next)) {
        setStatus("invalid");
        onChange(next, "invalid");
        return;
      }

      setStatus("checking");
      onChange(next, "checking");

      const id = ++requestIdRef.current;
      debounceRef.current = setTimeout(async () => {
        try {
          const available = await checkAvailable(next);
          if (id !== requestIdRef.current) return;
          const nextStatus: HandleStatus = available ? "available" : "taken";
          setStatus(nextStatus);
          onChange(next, nextStatus);
        } catch {
          if (id !== requestIdRef.current) return;
          setStatus("idle");
          onChange(next, "idle");
        }
      }, DEBOUNCE_MS);
    },
    [checkAvailable, onChange],
  );

  useEffect(() => {
    return () => {
      if (debounceRef.current) clearTimeout(debounceRef.current);
    };
  }, []);

  const hint = renderHint(value, status);

  return (
    <Field label="Handle" hint={hint}>
      <div className="relative flex items-center">
        <span className="pointer-events-none absolute left-md font-sans text-base text-text-secondary">
          @
        </span>
        <TextField
          value={value}
          onChange={(e) => {
            const cleaned = normalizeHandle(e.target.value);
            runCheck(cleaned);
          }}
          autoFocus={autoFocus}
          autoCapitalize="none"
          autoCorrect="off"
          autoComplete="username"
          spellCheck={false}
          maxLength={MAX_HANDLE_LENGTH}
          placeholder="yourhandle"
          className="pl-[32px]"
        />
      </div>
    </Field>
  );
}

function renderHint(value: string, status: HandleStatus) {
  if (!value) return null;
  if (status === "invalid") {
    return <span className="text-text-tertiary">{HANDLE_RULE_MESSAGE}</span>;
  }
  if (status === "checking") {
    return <span className="text-text-tertiary">Checking…</span>;
  }
  if (status === "available") {
    return <span className="text-verified">Available</span>;
  }
  if (status === "taken") {
    return <span className="text-accent">Already taken</span>;
  }
  return null;
}
