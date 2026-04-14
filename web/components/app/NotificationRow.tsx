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
  const status =
    notification.type === "collaborator" &&
    notification.collaborator_status === "pending"
      ? "Invite pending"
      : null;

  return (
    <article
      className={`flex items-start gap-md rounded-[22px] border border-border-light p-md shadow-[0_14px_32px_-26px_rgba(31,27,22,0.24)] ${
        notification.read ? "bg-card" : "bg-accent-soft"
      }`}
    >
      <Link href={`/${notification.profiles.handle}`}>
        <AvatarCircle
          url={notification.profiles.avatar_url}
          name={notification.profiles.name}
          size={44}
        />
      </Link>

      <div className="min-w-0 flex-1">
        <p className="font-sans text-sm leading-relaxed text-text-primary">
          <Link
            href={`/${notification.profiles.handle}`}
            className="font-semibold hover:text-accent"
          >
            {notification.profiles.name}
          </Link>{" "}
          {actionText(notification.type)}
          {projectHref ? (
            <>
              {" "}
              on{" "}
              <Link href={projectHref} className="font-semibold hover:text-accent">
                {notification.projects?.title ?? "your project"}
              </Link>
            </>
          ) : null}
        </p>

        <div className="mt-xs flex flex-wrap items-center gap-sm font-sans text-xs text-text-tertiary">
          <span>{timeSince(notification.created_at)}</span>
          {status ? (
            <span className="rounded-full bg-card px-sm py-[2px] text-accent">
              {status}
            </span>
          ) : null}
        </div>
      </div>

      {notification.projects?.thumbnail_url ? (
        <Link href={projectHref ?? "#"} className="shrink-0 rounded-md">
          {/* eslint-disable-next-line @next/next/no-img-element */}
          <img
            src={notification.projects.thumbnail_url}
            alt={notification.projects.title}
            className="h-12 w-12 rounded-md object-cover"
          />
        </Link>
      ) : null}
    </article>
  );
}
