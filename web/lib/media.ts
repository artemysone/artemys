export const MAX_GALLERY_IMAGES = 5;
export const MAX_VIDEO_BYTES = 100 * 1024 * 1024;
export const MAX_IMAGE_BYTES = 10 * 1024 * 1024;

export const IMAGE_MIME = new Set([
  "image/jpeg",
  "image/png",
  "image/webp",
  "image/heic",
]);

export const VIDEO_MIME = new Set([
  "video/mp4",
  "video/quicktime",
  "video/x-m4v",
]);

export type MediaFormat = "video" | "gallery";
export type MediaType = "image" | "video";

export function mediaTypeFor(file: File): MediaType | null {
  if (IMAGE_MIME.has(file.type)) return "image";
  if (VIDEO_MIME.has(file.type)) return "video";
  return null;
}

export function extensionFor(file: File): string {
  const fromName = file.name.split(".").pop()?.toLowerCase();
  if (fromName && /^[a-z0-9]{2,5}$/.test(fromName)) return fromName;
  const fromMime = file.type.split("/")[1]?.toLowerCase();
  if (fromMime === "jpeg") return "jpg";
  if (fromMime === "quicktime") return "mov";
  return fromMime ?? "bin";
}

export function validateMediaSet(
  format: MediaFormat,
  files: File[],
): string | null {
  if (files.length === 0) return "Add at least one image or video.";
  if (format === "video") {
    if (files.length !== 1) return "Video format accepts exactly one file.";
    const file = files[0];
    if (mediaTypeFor(file) !== "video") return "Pick a video file (mp4, mov).";
    if (file.size > MAX_VIDEO_BYTES)
      return "Video must be under 100 MB.";
  } else {
    if (files.length > MAX_GALLERY_IMAGES)
      return `Gallery accepts up to ${MAX_GALLERY_IMAGES} images.`;
    for (const file of files) {
      if (mediaTypeFor(file) !== "image")
        return "Gallery format only accepts images.";
      if (file.size > MAX_IMAGE_BYTES)
        return "Each image must be under 10 MB.";
    }
  }
  return null;
}

const LOOM_RE = /^(https?:\/\/)?(www\.)?loom\.com\/share\/[a-z0-9]+/i;
const YOUTUBE_RE =
  /^(https?:\/\/)?(www\.)?(youtube\.com\/watch\?v=|youtu\.be\/)[a-z0-9_-]+/i;
const VIMEO_RE = /^(https?:\/\/)?(www\.)?vimeo\.com\/\d+/i;

export function detectEmbedUrl(text: string): string | null {
  const trimmed = text.trim();
  if (!trimmed) return null;
  if (LOOM_RE.test(trimmed) || YOUTUBE_RE.test(trimmed) || VIMEO_RE.test(trimmed))
    return trimmed.startsWith("http") ? trimmed : `https://${trimmed}`;
  return null;
}
