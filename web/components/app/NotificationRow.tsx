import Link from "next/link";
import { AvatarCircle } from "@/components/app/AvatarCircle";
import { timeSince } from "@/lib/format";
import type { AppNotification } from "@/lib/notifications";

type Props = {
  notification: AppNotification;
};

function actionText(type: AppNotification["type"]) {
  switch (type) {
    case "like":
      return "liked your project";
    case "follow":
      return "started following you";
    case "comment":
      return "commented on your project";
    case "collaborator":
      return "tagged you as a collaborator";
  }
}

export function NotificationRow({ notification }: Props) {
  const projectHandle = notification.projects?.profiles?.handle;
  const projectHref =
    notification.project_id && projectHandle
      ? `/${projectHandle}/${notification.project_id}`
      : null;

  return (
    <article
      className={`flex items-center gap-sm px-lg py-md ${
        notification.read ? "bg-card" : "bg-accent-soft"
      }`}
    >
      <Link href={`/${notification.profiles.handle}`}>
        <AvatarCircle
          url={notification.profiles.avatar_url}
          name={notification.profiles.name}
          size={28}
        />
      </Link>

      <div className="min-w-0 flex-1">
        <p className="font-sans text-sm leading-5 text-text-primary">
          <Link
            href={`/${notification.profiles.handle}`}
            className="font-semibold hover:text-accent"
          >
            {notification.profiles.name}
          </Link>{" "}
          {actionText(notification.type)}
        </p>
        <div className="mt-[2px] flex flex-wrap items-center gap-sm">
          <span className="font-sans text-xs text-text-secondary">
            {timeSince(notification.created_at)}
          </span>
          {notification.type === "collaborator" &&
          notification.collaborator_status === "pending" ? (
            <span className="rounded-full bg-card px-sm py-[3px] font-sans text-[11px] text-accent">
              Invite pending
            </span>
          ) : null}
        </div>
      </div>

      {notification.projects?.thumbnail_url && projectHref ? (
        <Link href={projectHref} className="shrink-0">
          {/* eslint-disable-next-line @next/next/no-img-element */}
          <img
            src={notification.projects.thumbnail_url}
            alt={notification.projects.title}
            className="h-10 w-10 rounded-sm object-cover"
          />
        </Link>
      ) : null}
    </article>
  );
}
