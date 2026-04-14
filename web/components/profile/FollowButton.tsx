"use client";

import { useRouter } from "next/navigation";
import { useState, useTransition } from "react";
import { toggleFollow } from "@/app/[handle]/actions";

type Props = {
  handle: string;
  initialFollowing: boolean;
};

export function FollowButton({ handle, initialFollowing }: Props) {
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
    "inline-flex items-center justify-center px-lg py-sm rounded-md font-sans text-sm font-medium transition-colors disabled:opacity-60";
  const primary = "bg-accent text-white hover:bg-accent-hover";
  const ghost =
    "bg-input text-text-primary border border-border hover:bg-border-light";

  return (
    <button
      type="button"
      onClick={handleClick}
      disabled={pending}
      className={`${base} ${isFollowing ? ghost : primary}`}
    >
      {pending ? "…" : isFollowing ? "Following" : "Follow"}
    </button>
  );
}
