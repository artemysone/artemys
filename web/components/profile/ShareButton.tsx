"use client";

import { useState } from "react";

type Props = {
  /** Path segment(s) after the origin — e.g. "jeff" or "jeff/a3f9b8c2". */
  path: string;
  /** Share sheet title. */
  title?: string;
};

export function ShareButton({ path, title }: Props) {
  const [copied, setCopied] = useState(false);

  const handleClick = async () => {
    const clean = path.replace(/^\/+/, "");
    const url =
      typeof window !== "undefined"
        ? `${window.location.origin}/${clean}`
        : `/${clean}`;

    try {
      if (navigator.share) {
        await navigator.share({
          url,
          title: title ?? `Artemys — ${clean}`,
        });
        return;
      }
    } catch {
      // user cancelled or share unavailable — fall through to copy
    }

    try {
      await navigator.clipboard.writeText(url);
      setCopied(true);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      // swallow — nothing we can do without clipboard or share
    }
  };

  return (
    <button
      type="button"
      onClick={handleClick}
      className="inline-flex items-center justify-center px-lg py-sm rounded-md font-sans text-sm font-medium bg-input text-text-primary border border-border hover:bg-border-light transition-colors"
    >
      {copied ? "Link copied" : "Share"}
    </button>
  );
}
