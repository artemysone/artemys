"use client";

import { useLayoutEffect, useRef, useState } from "react";

export function ProjectDescription({ text }: { text: string }) {
  const ref = useRef<HTMLParagraphElement>(null);
  const [expanded, setExpanded] = useState(false);
  const [canExpand, setCanExpand] = useState(false);

  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    setCanExpand(el.scrollHeight - el.clientHeight > 1);
  }, [text]);

  return (
    <div className="px-sm pt-1">
      <p
        ref={ref}
        className={`font-sans text-sm leading-[1.45] text-text-secondary ${
          expanded ? "" : "line-clamp-2"
        }`}
      >
        {text}
      </p>
      {canExpand ? (
        <button
          type="button"
          onClick={() => setExpanded((v) => !v)}
          className="mt-[2px] font-sans text-sm font-semibold text-accent"
        >
          {expanded ? "See less" : "See more"}
        </button>
      ) : null}
    </div>
  );
}
