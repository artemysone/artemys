"use client";

import { useState } from "react";

type Props = {
  /** Path segment(s) after the origin — e.g. "jeff" or "jeff/a3f9b8c2". */
  path: string;
  /** Share sheet title. */
  title?: string;
  className?: string;
};

export function ShareButton({ path, title, className = "" }: Props) {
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
      className={`inline-flex min-h-10 items-center justify-center rounded-md border border-border bg-input px-lg py-sm font-sans text-[13px] font-semibold text-text-primary transition-colors hover:bg-border-light ${className}`.trim()}
    >
      {copied ? "Link copied" : "Share"}
    </button>
  );
}
