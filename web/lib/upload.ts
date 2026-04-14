import { createClient } from "@/lib/supabase/client";
import { extensionFor, mediaTypeFor } from "@/lib/media";

export type UploadedAsset = {
  mediaUrl: string;
  mediaType: "image" | "video";
  thumbnailUrl: string | null;
  storagePath: string;
  thumbnailPath: string | null;
};

export async function uploadProjectFiles(
  userId: string,
  projectId: string,
  files: File[],
): Promise<UploadedAsset[]> {
  const supabase = createClient();
  const results: UploadedAsset[] = [];

  for (let i = 0; i < files.length; i++) {
    const file = files[i];
    const type = mediaTypeFor(file);
    if (!type) throw new Error(`Unsupported file type: ${file.type}`);

    const key = i === 0 ? "primary" : `media-${i}`;
    const ext = extensionFor(file);
    const path = `${userId}/${projectId}/${key}.${ext}`;

    const { error } = await supabase.storage
      .from("project-media")
      .upload(path, file, { upsert: true, contentType: file.type });
    if (error) throw error;

    const {
      data: { publicUrl },
    } = supabase.storage.from("project-media").getPublicUrl(path);

    let thumbnailUrl: string | null = null;
    let thumbnailPath: string | null = null;
    if (type === "video") {
      const thumb = await extractVideoThumbnail(file).catch(() => null);
      if (thumb) {
        thumbnailPath = `${userId}/${projectId}/${key}-thumb.jpg`;
        const { error: thumbError } = await supabase.storage
          .from("project-media")
          .upload(thumbnailPath, thumb, {
            upsert: true,
            contentType: "image/jpeg",
          });
        if (!thumbError) {
          const {
            data: { publicUrl: thumbPublicUrl },
          } = supabase.storage.from("project-media").getPublicUrl(thumbnailPath);
          thumbnailUrl = `${thumbPublicUrl}?t=${Date.now()}`;
        } else {
          thumbnailPath = null;
        }
      }
    }

    results.push({
      mediaUrl: publicUrl,
      mediaType: type,
      thumbnailUrl,
      storagePath: path,
      thumbnailPath,
    });
  }

  return results;
}

export async function cleanupUploadedAssets(assets: UploadedAsset[]) {
  if (assets.length === 0) return;
  const supabase = createClient();
  const paths = assets.flatMap((a) =>
    [a.storagePath, a.thumbnailPath].filter((p): p is string => !!p),
  );
  if (paths.length === 0) return;
  await supabase.storage.from("project-media").remove(paths);
}

async function extractVideoThumbnail(file: File): Promise<Blob | null> {
  const url = URL.createObjectURL(file);
  try {
    const video = document.createElement("video");
    video.preload = "metadata";
    video.src = url;
    video.muted = true;
    video.playsInline = true;

    await new Promise<void>((resolve, reject) => {
      video.onloadeddata = () => resolve();
      video.onerror = () => reject(new Error("Could not read video."));
    });
    video.currentTime = 0;
    await new Promise<void>((resolve) => {
      video.onseeked = () => resolve();
    });

    const canvas = document.createElement("canvas");
    canvas.width = video.videoWidth;
    canvas.height = video.videoHeight;
    const ctx = canvas.getContext("2d");
    if (!ctx) return null;
    ctx.drawImage(video, 0, 0);

    return await new Promise<Blob | null>((resolve) =>
      canvas.toBlob((blob) => resolve(blob), "image/jpeg", 0.8),
    );
  } finally {
    URL.revokeObjectURL(url);
  }
}
