"use client";

import { useRouter } from "next/navigation";
import { useTransition } from "react";
import { deleteComment } from "@/app/[handle]/[id]/actions";

type Props = {
  handle: string;
  projectId: string;
  commentId: string;
};

export function DeleteCommentButton({ handle, projectId, commentId }: Props) {
  const router = useRouter();
  const [pending, startTransition] = useTransition();

  const handleClick = () => {
    if (pending) return;
    startTransition(async () => {
      const result = await deleteComment(handle, projectId, commentId);
      if (result.ok) router.refresh();
    });
  };

  return (
    <button
      type="button"
      onClick={handleClick}
      disabled={pending}
      aria-label="Delete comment"
      className="text-text-tertiary hover:text-liked transition-colors disabled:opacity-50"
    >
      <svg
        width="14"
        height="14"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden
      >
        <path d="M3 6h18M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2m3 0v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6h14z" />
      </svg>
    </button>
  );
}
