"use client";

import { useState } from "react";

type VideoMedia = {
  format: "video";
  url: string;
  thumbnailUrl?: string | null;
};

type GalleryMedia = {
  format: "gallery";
  items: { url: string; id: string }[];
};

type Props = {
  media: VideoMedia | GalleryMedia;
  title: string;
};

export function MediaViewer({ media, title }: Props) {
  if (media.format === "video") {
    return (
      <div className="relative w-full aspect-[4/5] overflow-hidden rounded-[22px] bg-ink">
        <video
          src={media.url}
          poster={media.thumbnailUrl ?? undefined}
          controls
          playsInline
          className="h-full w-full object-contain"
        />
      </div>
    );
  }

  return <Gallery items={media.items} title={title} />;
}

function Gallery({
  items,
  title,
}: {
  items: GalleryMedia["items"];
  title: string;
}) {
  const [active, setActive] = useState(0);
  if (items.length === 0) {
    return (
      <div className="flex aspect-[4/5] w-full items-center justify-center rounded-[22px] bg-input font-serif text-text-tertiary">
        No media
      </div>
    );
  }

  const current = items[active];

  return (
    <div className="flex flex-col gap-md">
      <div className="relative w-full aspect-[4/5] overflow-hidden rounded-[22px] bg-input">
        {/* eslint-disable-next-line @next/next/no-img-element */}
        <img
          src={current.url}
          alt={`${title} — image ${active + 1}`}
          className="h-full w-full object-contain"
        />
      </div>
      {items.length > 1 ? (
        <div className="flex gap-sm overflow-x-auto pb-xs">
          {items.map((item, i) => (
            <button
              key={item.id}
              type="button"
              onClick={() => setActive(i)}
              aria-label={`Show image ${i + 1}`}
              className={`shrink-0 h-16 w-16 rounded-md overflow-hidden border-2 transition-colors ${
                i === active ? "border-accent" : "border-transparent"
              }`}
            >
              {/* eslint-disable-next-line @next/next/no-img-element */}
              <img
                src={item.url}
                alt=""
                className="h-full w-full object-cover"
              />
            </button>
          ))}
        </div>
      ) : null}
    </div>
  );
}
