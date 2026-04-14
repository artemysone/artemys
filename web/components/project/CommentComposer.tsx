"use client";

import { useRouter } from "next/navigation";
import { useRef, useState, useTransition } from "react";
import { addComment } from "@/app/[handle]/[id]/actions";

type Props = {
  handle: string;
  projectId: string;
};

export function CommentComposer({ handle, projectId }: Props) {
  const router = useRouter();
  const [text, setText] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [pending, startTransition] = useTransition();
  const textareaRef = useRef<HTMLTextAreaElement>(null);

  const handleSubmit = () => {
    const value = text.trim();
    if (!value || pending) return;
    setError(null);

    startTransition(async () => {
      const result = await addComment(handle, projectId, value);
      if (result.ok) {
        setText("");
        router.refresh();
        textareaRef.current?.focus();
        return;
      }
      if ("needsAuth" in result) {
        router.push(result.redirect);
        return;
      }
      setError(result.error);
    });
  };

  return (
    <div className="rounded-md bg-input border border-border focus-within:border-accent transition-colors">
      <textarea
        ref={textareaRef}
        value={text}
        onChange={(e) => setText(e.target.value)}
        placeholder="Add a comment…"
        maxLength={500}
        rows={2}
        className="w-full resize-none bg-transparent px-md py-sm font-sans text-sm text-text-primary placeholder:text-text-tertiary focus:outline-none"
        onKeyDown={(e) => {
          if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) {
            e.preventDefault();
            handleSubmit();
          }
        }}
      />
      <div className="flex items-center justify-between px-md pb-sm">
        <span className="font-sans text-xs text-text-tertiary">
          {error ?? `${text.length} / 500`}
        </span>
        <button
          type="button"
          disabled={!text.trim() || pending}
          onClick={handleSubmit}
          className="inline-flex items-center justify-center px-md py-[6px] rounded-md font-sans text-sm font-medium bg-accent text-white hover:bg-accent-hover transition-colors disabled:opacity-60 disabled:cursor-not-allowed"
        >
          {pending ? "Posting…" : "Post"}
        </button>
      </div>
    </div>
  );
}
