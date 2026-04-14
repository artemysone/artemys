"use client";

import { useEffect, useMemo, useState } from "react";
import { createClient } from "@/lib/supabase/client";

type Tag = { id: string; name: string };

type Props = {
  selected: string[];
  onChange: (next: string[]) => void;
};

export function TagPicker({ selected, onChange }: Props) {
  const [tags, setTags] = useState<Tag[]>([]);
  const [query, setQuery] = useState("");

  useEffect(() => {
    let active = true;
    (async () => {
      const supabase = createClient();
      const { data } = await supabase
        .from("tags")
        .select("id, name")
        .order("name", { ascending: true });
      if (!active) return;
      setTags((data as Tag[]) ?? []);
    })();
    return () => {
      active = false;
    };
  }, []);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return tags;
    return tags.filter((t) => t.name.toLowerCase().includes(q));
  }, [tags, query]);

  const toggle = (id: string) => {
    onChange(
      selected.includes(id)
        ? selected.filter((x) => x !== id)
        : [...selected, id],
    );
  };

  return (
    <div className="space-y-sm">
      <input
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        placeholder="Search tags…"
        className="w-full rounded-[10px] border-[1.5px] border-border bg-input px-sm py-[10px] font-sans text-sm text-text-primary placeholder:text-text-tertiary focus:border-accent focus:bg-card focus:outline-none"
      />
      <div className="flex flex-wrap gap-xs">
        {filtered.slice(0, 40).map((t) => {
          const active = selected.includes(t.id);
          return (
            <button
              key={t.id}
              type="button"
              onClick={() => toggle(t.id)}
              className={`rounded-full border px-sm py-1 font-sans text-xs transition ${
                active
                  ? "border-accent bg-accent text-white"
                  : "border-border bg-card text-text-secondary hover:border-text-tertiary"
              }`}
            >
              {t.name}
            </button>
          );
        })}
        {filtered.length === 0 && tags.length > 0 ? (
          <span className="font-sans text-xs text-text-tertiary">
            No tags match.
          </span>
        ) : null}
      </div>
    </div>
  );
}
