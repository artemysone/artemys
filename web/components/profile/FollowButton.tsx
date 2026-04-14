"use client";

import { useRouter } from "next/navigation";
import { useState, useTransition } from "react";
import { toggleFollow } from "@/app/[handle]/actions";

type Props = {
  handle: string;
  initialFollowing: boolean;
  className?: string;
};

export function FollowButton({
  handle,
  initialFollowing,
  className = "",
}: Props) {
  const router = useRouter();
  const [isFollowing, setIsFollowing] = useState(initialFollowing);
  const [pending, startTransition] = useTransition();

  const handleClick = () => {
    startTransition(async () => {
      const result = await toggleFollow(handle);
      if ("needsAuth" in result && result.needsAuth) {
        router.push(result.redirect);
        return;
      }
      if (result.ok) {
        setIsFollowing(result.isFollowing);
        router.refresh();
      }
    });
  };

  const base =
    "inline-flex min-h-10 items-center justify-center rounded-md px-lg py-sm font-sans text-[13px] font-semibold transition-colors disabled:opacity-60";
  const primary = "bg-accent text-white hover:bg-accent-hover";
  const ghost =
    "border border-border bg-input text-text-primary hover:bg-border-light";

  return (
    <button
      type="button"
      onClick={handleClick}
      disabled={pending}
      className={`${base} ${isFollowing ? ghost : primary} ${className}`.trim()}
    >
      {pending ? "…" : isFollowing ? "Following" : "Follow"}
    </button>
  );
}
