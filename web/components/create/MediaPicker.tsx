"use client";

import { useEffect, useMemo } from "react";
import { Dropzone } from "./Dropzone";
import {
  MAX_GALLERY_IMAGES,
  type MediaFormat,
  mediaTypeFor,
  validateMediaSet,
} from "@/lib/media";

type Props = {
  format: MediaFormat;
  files: File[];
  onChange: (next: File[]) => void;
};

export function MediaPicker({ format, files, onChange }: Props) {
  const accept =
    format === "video"
      ? "video/mp4,video/quicktime,video/x-m4v"
      : "image/jpeg,image/png,image/webp,image/heic";
  const error = useMemo(
    () => (files.length > 0 ? validateMediaSet(format, files) : null),
    [format, files],
  );

  const previews = useMemo(
    () => files.map((f) => ({ file: f, url: URL.createObjectURL(f) })),
    [files],
  );
  useEffect(() => {
    return () => previews.forEach((p) => URL.revokeObjectURL(p.url));
  }, [previews]);

  const handleFiles = (incoming: File[]) => {
    const valid = incoming.filter((f) => mediaTypeFor(f) !== null);
    if (format === "video") {
      const video = valid.find((f) => mediaTypeFor(f) === "video");
      if (video) onChange([video]);
      return;
    }
    const images = valid.filter((f) => mediaTypeFor(f) === "image");
    onChange([...files, ...images].slice(0, MAX_GALLERY_IMAGES));
  };

  const remove = (idx: number) =>
    onChange(files.filter((_, i) => i !== idx));

  const canAddMore =
    format === "video" ? files.length === 0 : files.length < MAX_GALLERY_IMAGES;

  return (
    <div className="space-y-sm">
      {previews.length > 0 ? (
        <div className="grid grid-cols-3 gap-sm">
          {previews.map((p, i) => (
            <div
              key={`${p.file.name}-${i}`}
              className="group relative aspect-square overflow-hidden rounded-md bg-input"
            >
              {mediaTypeFor(p.file) === "video" ? (
                // eslint-disable-next-line jsx-a11y/media-has-caption
                <video
                  src={p.url}
                  className="h-full w-full object-cover"
                  muted
                  playsInline
                />
              ) : (
                // eslint-disable-next-line @next/next/no-img-element
                <img
                  src={p.url}
                  alt=""
                  className="h-full w-full object-cover"
                />
              )}
              <button
                type="button"
                onClick={() => remove(i)}
                className="absolute right-1 top-1 rounded-full bg-ink/70 px-2 py-0.5 font-sans text-xs text-white opacity-0 transition group-hover:opacity-100"
              >
                Remove
              </button>
            </div>
          ))}
        </div>
      ) : null}

      {canAddMore ? (
        <Dropzone
          accept={accept}
          multiple={format === "gallery"}
          onFiles={handleFiles}
          className="flex min-h-[160px] items-center justify-center p-lg text-center"
        >
          <div className="font-sans text-sm text-text-secondary">
            <div>
              Drop {format === "video" ? "a video" : "images"} here,{" "}
              <span className="text-accent">or click to pick</span>
            </div>
            <div className="mt-xs text-xs text-text-tertiary">
              {format === "video"
                ? "MP4 or MOV · up to 100 MB"
                : `JPG, PNG, or WEBP · up to ${MAX_GALLERY_IMAGES} images · 10 MB each`}
            </div>
          </div>
        </Dropzone>
      ) : null}

      {error ? (
        <div className="font-sans text-xs text-accent">{error}</div>
      ) : null}
    </div>
  );
}
