"use client";

import { useEffect, useRef, useState } from "react";
import { createClient } from "@/lib/supabase/client";

type Profile = {
  id: string;
  name: string;
  handle: string;
  avatar_url: string | null;
};

export type CollaboratorEntry = {
  user_id: string;
  name: string;
  handle: string;
  avatar_url: string | null;
  role: string;
};

type Props = {
  collaborators: CollaboratorEntry[];
  onChange: (next: CollaboratorEntry[]) => void;
  currentUserId: string;
};

const DEBOUNCE_MS = 250;

export function CollaboratorSearch({
  collaborators,
  onChange,
  currentUserId,
}: Props) {
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<Profile[]>([]);
  const [open, setOpen] = useState(false);
  const debounceRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const requestIdRef = useRef(0);

  useEffect(() => {
    if (debounceRef.current) clearTimeout(debounceRef.current);
    const q = query.trim();
    if (q.length < 2) {
      setResults([]);
      return;
    }
    const id = ++requestIdRef.current;
    debounceRef.current = setTimeout(async () => {
      const supabase = createClient();
      const { data } = await supabase
        .from("profiles")
        .select("id, name, handle, avatar_url")
        .or(`name.ilike.*${q}*,handle.ilike.*${q}*`)
        .limit(8);
      if (id !== requestIdRef.current) return;
      setResults((data as Profile[]) ?? []);
    }, DEBOUNCE_MS);
    return () => {
      if (debounceRef.current) clearTimeout(debounceRef.current);
    };
  }, [query]);

  const add = (p: Profile) => {
    if (p.id === currentUserId) return;
    if (collaborators.some((c) => c.user_id === p.id)) return;
    onChange([
      ...collaborators,
      {
        user_id: p.id,
        name: p.name,
        handle: p.handle,
        avatar_url: p.avatar_url,
        role: "",
      },
    ]);
    setQuery("");
    setResults([]);
    setOpen(false);
  };

  const updateRole = (user_id: string, role: string) => {
    onChange(
      collaborators.map((c) => (c.user_id === user_id ? { ...c, role } : c)),
    );
  };

  const remove = (user_id: string) => {
    onChange(collaborators.filter((c) => c.user_id !== user_id));
  };

  return (
    <div className="space-y-sm">
      {collaborators.length > 0 ? (
        <ul className="space-y-xs">
          {collaborators.map((c) => (
            <li
              key={c.user_id}
              className="flex items-center gap-sm rounded-md border border-border-light bg-card px-sm py-xs"
            >
              <AvatarCircle name={c.name} url={c.avatar_url} />
              <div className="min-w-0 flex-1">
                <div className="truncate font-sans text-sm font-medium text-text-primary">
                  {c.name}
                </div>
                <div className="truncate font-sans text-xs text-text-tertiary">
                  @{c.handle}
                </div>
              </div>
              <input
                value={c.role}
                onChange={(e) => updateRole(c.user_id, e.target.value)}
                placeholder="role (optional)"
                className="w-[120px] border-none bg-transparent font-sans text-xs text-text-secondary placeholder:text-text-tertiary focus:outline-none"
              />
              <button
                type="button"
                onClick={() => remove(c.user_id)}
                className="font-sans text-xs text-text-tertiary hover:text-accent"
                aria-label={`Remove ${c.name}`}
              >
                ×
              </button>
            </li>
          ))}
        </ul>
      ) : null}

      <div className="relative">
        <input
          value={query}
          onChange={(e) => {
            setQuery(e.target.value);
            setOpen(true);
          }}
          onFocus={() => setOpen(true)}
          onBlur={() => setTimeout(() => setOpen(false), 120)}
          placeholder="Search by name or handle…"
          className="w-full rounded-[10px] border-[1.5px] border-border bg-input px-sm py-[10px] font-sans text-sm text-text-primary placeholder:text-text-tertiary focus:border-accent focus:bg-card focus:outline-none"
        />
        {open && results.length > 0 ? (
          <div className="absolute left-0 right-0 top-full z-10 mt-xs overflow-hidden rounded-md border border-border-light bg-card shadow-lg">
            {results
              .filter((p) => p.id !== currentUserId)
              .filter(
                (p) => !collaborators.some((c) => c.user_id === p.id),
              )
              .map((p) => (
                <button
                  key={p.id}
                  type="button"
                  onMouseDown={(e) => e.preventDefault()}
                  onClick={() => add(p)}
                  className="flex w-full items-center gap-sm px-sm py-xs text-left transition hover:bg-accent-soft"
                >
                  <AvatarCircle name={p.name} url={p.avatar_url} />
                  <div className="min-w-0 flex-1">
                    <div className="truncate font-sans text-sm text-text-primary">
                      {p.name}
                    </div>
                    <div className="truncate font-sans text-xs text-text-tertiary">
                      @{p.handle}
                    </div>
                  </div>
                </button>
              ))}
          </div>
        ) : null}
      </div>
    </div>
  );
}

function AvatarCircle({
  name,
  url,
}: {
  name: string;
  url: string | null;
}) {
  if (url) {
    // eslint-disable-next-line @next/next/no-img-element
    return (
      <img
        src={url}
        alt=""
        className="h-7 w-7 shrink-0 rounded-full object-cover"
      />
    );
  }
  const initial = name.trim().charAt(0).toUpperCase() || "?";
  return (
    <div className="flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-accent-soft font-sans text-xs font-medium text-accent">
      {initial}
    </div>
  );
}
