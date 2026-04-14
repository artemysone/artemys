"use client";

import { useRouter } from "next/navigation";
import { useState, useTransition } from "react";
import { toggleLike } from "@/app/[handle]/[id]/actions";

type Props = {
  handle: string;
  projectId: string;
  initialLiked: boolean;
  initialCount: number;
};

export function LikeButton({
  handle,
  projectId,
  initialLiked,
  initialCount,
}: Props) {
  const router = useRouter();
  const [liked, setLiked] = useState(initialLiked);
  const [count, setCount] = useState(initialCount);
  const [pending, startTransition] = useTransition();

  const handleClick = () => {
    const nextLiked = !liked;
    const nextCount = count + (nextLiked ? 1 : -1);
    setLiked(nextLiked);
    setCount(nextCount);

    startTransition(async () => {
      const result = await toggleLike(handle, projectId);
      if ("needsAuth" in result && result.needsAuth) {
        setLiked(!nextLiked);
        setCount(count);
        router.push(result.redirect);
        return;
      }
      if (!result.ok) {
        setLiked(!nextLiked);
        setCount(count);
        return;
      }
      setLiked(result.liked);
    });
  };

  return (
    <button
      type="button"
      onClick={handleClick}
      disabled={pending}
      aria-pressed={liked}
      className="inline-flex items-center gap-[6px] font-sans text-sm text-text-secondary hover:text-text-primary transition-colors disabled:opacity-70"
    >
      <HeartIcon filled={liked} />
      <span>{formatCount(count)}</span>
    </button>
  );
}

function HeartIcon({ filled }: { filled: boolean }) {
  return (
    <svg
      width="20"
      height="20"
      viewBox="0 0 24 24"
      fill={filled ? "#E25555" : "none"}
      stroke={filled ? "#E25555" : "currentColor"}
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      <path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z" />
    </svg>
  );
}

function formatCount(n: number): string {
  if (n < 1000) return String(n);
  if (n < 10_000) return `${(n / 1000).toFixed(1)}k`;
  return `${Math.round(n / 1000)}k`;
}
