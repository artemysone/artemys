"use client";

import { useRouter } from "next/navigation";
import Link from "next/link";
import { useCallback, useEffect, useMemo, useState } from "react";
import { AppShell, MobileAppBar } from "@/components/app/AppShell";
import { MediaPicker } from "@/components/create/MediaPicker";
import { ChipInput } from "@/components/create/ChipInput";
import { TagPicker } from "@/components/create/TagPicker";
import {
  CollaboratorSearch,
  type CollaboratorEntry,
} from "@/components/create/CollaboratorSearch";
import { Button, Field, TextField } from "@/components/Field";
import { FormMessage } from "@/components/FormMessage";
import { createClient } from "@/lib/supabase/client";
import { type MediaFormat, validateMediaSet, detectEmbedUrl } from "@/lib/media";
import {
  cleanupUploadedAssets,
  uploadProjectFiles,
} from "@/lib/upload";
import {
  loadDraft,
  useDraftAutosave,
} from "@/lib/hooks/useDraftAutosave";
import {
  createProjectShell,
  finalizeProjectMedia,
  rollbackProject,
} from "./actions";

const DRAFT_KEY_PREFIX = "artemys:new-project-draft";

type DraftShape = {
  format: MediaFormat;
  title: string;
  description: string;
  demoUrl: string;
  repoUrl: string;
  techStack: string[];
  tagIds: string[];
  collaborators: CollaboratorEntry[];
};

const emptyDraft: DraftShape = {
  format: "gallery",
  title: "",
  description: "",
  demoUrl: "",
  repoUrl: "",
  techStack: [],
  tagIds: [],
  collaborators: [],
};

function isDirtyDraft(d: DraftShape): boolean {
  return (
    d.title.trim().length > 0 ||
    d.description.trim().length > 0 ||
    d.demoUrl.trim().length > 0 ||
    d.repoUrl.trim().length > 0 ||
    d.techStack.length > 0 ||
    d.tagIds.length > 0 ||
    d.collaborators.length > 0
  );
}

export default function NewProjectPage() {
  const router = useRouter();

  const [userId, setUserId] = useState<string | null>(null);
  const [draft, setDraft] = useState<DraftShape>(emptyDraft);
  const [files, setFiles] = useState<File[]>([]);
  const [savedDraftAt, setSavedDraftAt] = useState<number | null>(null);
  const [restorePrompt, setRestorePrompt] = useState<number | null>(null);

  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const draftKey = userId ? `${DRAFT_KEY_PREFIX}:${userId}` : null;

  useEffect(() => {
    (async () => {
      const supabase = createClient();
      const {
        data: { user },
      } = await supabase.auth.getUser();
      if (user) {
        setUserId(user.id);
        const existing = loadDraft<DraftShape>(
          `${DRAFT_KEY_PREFIX}:${user.id}`,
        );
        if (existing && isDirtyDraft(existing.data)) {
          setRestorePrompt(existing.savedAt);
        }
      }
    })();
  }, []);

  const { savedAt, clear: clearDraft } = useDraftAutosave<DraftShape>(
    draftKey ?? `${DRAFT_KEY_PREFIX}:anon`,
    draft,
    isDirtyDraft,
  );
  useEffect(() => setSavedDraftAt(savedAt), [savedAt]);

  const restoreDraft = () => {
    if (!userId) return;
    const existing = loadDraft<DraftShape>(`${DRAFT_KEY_PREFIX}:${userId}`);
    if (existing) setDraft(existing.data);
    setRestorePrompt(null);
  };
  const discardDraft = () => {
    clearDraft();
    setRestorePrompt(null);
  };

  const update = useCallback(
    <K extends keyof DraftShape>(key: K, value: DraftShape[K]) => {
      setDraft((prev) => ({ ...prev, [key]: value }));
    },
    [],
  );

  const submit = useCallback(async () => {
    setError(null);
    const trimmedTitle = draft.title.trim();
    if (!trimmedTitle) return setError("Title is required.");
    const mediaError = validateMediaSet(draft.format, files);
    if (mediaError) return setError(mediaError);
    if (!userId) return setError("You need to sign in again.");

    setSubmitting(true);

    const shell = await createProjectShell({
      title: trimmedTitle,
      description: draft.description.trim(),
      mediaFormat: draft.format,
      demoUrl: draft.demoUrl,
      repoUrl: draft.repoUrl,
      techStack: draft.techStack,
      tagIds: draft.tagIds,
      collaborators: draft.collaborators.map((c) => ({
        user_id: c.user_id,
        role: c.role.trim(),
      })),
    });
    if ("error" in shell) {
      setSubmitting(false);
      return setError(shell.error);
    }

    let uploaded: Awaited<ReturnType<typeof uploadProjectFiles>> = [];
    try {
      uploaded = await uploadProjectFiles(userId, shell.projectId, files);
      const primary = uploaded[0];
      const result = await finalizeProjectMedia({
        projectId: shell.projectId,
        mediaUrl: primary.mediaUrl,
        mediaType: primary.mediaType,
        thumbnailUrl: primary.thumbnailUrl,
        items: uploaded.map((asset, i) => ({
          mediaUrl: asset.mediaUrl,
          mediaType: asset.mediaType,
          thumbnailUrl: asset.thumbnailUrl,
          sortOrder: i,
        })),
      });
      if ("error" in result) throw new Error(result.error);
      clearDraft();
      // TODO: swap for `/[handle]/[projectId]` once #7 lands.
      router.push("/feed");
    } catch (err) {
      await cleanupUploadedAssets(uploaded).catch(() => {});
      await rollbackProject(shell.projectId).catch(() => {});
      setError(err instanceof Error ? err.message : "Something went wrong.");
      setSubmitting(false);
    }
  }, [draft, files, userId, router, clearDraft]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === "Enter") {
        e.preventDefault();
        void submit();
      }
      if (e.key === "Escape" && !submitting) {
        e.preventDefault();
        router.push("/feed");
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [submit, submitting, router]);

  useEffect(() => {
    const onPaste = (e: ClipboardEvent) => {
      const text = e.clipboardData?.getData("text");
      if (text) {
        const detected = detectEmbedUrl(text);
        if (detected && !draft.demoUrl) {
          update("demoUrl", detected);
          return;
        }
      }
      const clipFiles = Array.from(e.clipboardData?.files ?? []);
      if (clipFiles.length)
        setFiles((prev) => dedupeFiles([...prev, ...clipFiles]));
    };
    window.addEventListener("paste", onPaste);
    return () => window.removeEventListener("paste", onPaste);
  }, [draft.demoUrl, update]);

  const detectedEmbed = useMemo(
    () => detectEmbedUrl(draft.demoUrl),
    [draft.demoUrl],
  );

  return (
    <AppShell
      active="create"
      appBar={
        <MobileAppBar
          bordered
          leftSlot={
            <Link href="/feed" className="text-text-primary" aria-label="Back to feed">
              <ArrowLeftIcon />
            </Link>
          }
        />
      }
    >
      <div className="px-lg pb-xl pt-sm">
        <div className="mb-lg flex items-center justify-between gap-md">
          <div>
            <div className="font-display text-xl text-text-primary">New project</div>
            <DraftStatus savedAt={savedDraftAt} />
          </div>
          <Button
            onClick={() => void submit()}
            disabled={submitting}
            className="px-lg"
          >
            {submitting ? "Posting…" : "Post"}
          </Button>
        </div>

        <div className="space-y-lg">
          {restorePrompt ? (
            <RestoreBanner
              savedAt={restorePrompt}
              onRestore={restoreDraft}
              onDiscard={discardDraft}
            />
          ) : null}
          {error ? <FormMessage error={error} /> : null}

          <textarea
            value={draft.title}
            onChange={(e) => update("title", e.target.value)}
            placeholder="Project title"
            rows={1}
            className="w-full resize-none border-none bg-transparent font-serif text-4xl font-semibold leading-tight text-text-primary placeholder:text-text-tertiary focus:outline-none"
          />
          <textarea
            value={draft.description}
            onChange={(e) => update("description", e.target.value)}
            placeholder="What did you build? What problem does it solve? What was hard about it?"
            rows={10}
            className="w-full resize-none border-none bg-transparent font-sans text-base leading-relaxed text-text-primary placeholder:text-text-tertiary focus:outline-none"
          />

          <section>
            <SectionLabel>Format</SectionLabel>
            <div className="flex gap-sm">
              <FormatButton
                active={draft.format === "gallery"}
                onClick={() => {
                  update("format", "gallery");
                  setFiles([]);
                }}
              >
                Gallery
              </FormatButton>
              <FormatButton
                active={draft.format === "video"}
                onClick={() => {
                  update("format", "video");
                  setFiles([]);
                }}
              >
                Video
              </FormatButton>
            </div>
          </section>

          <section>
            <SectionLabel>Media</SectionLabel>
            <MediaPicker
              format={draft.format}
              files={files}
              onChange={setFiles}
            />
          </section>

          <section className="space-y-md">
            <SectionLabel>Links</SectionLabel>
            <Field
              label="Demo URL"
              optional
              hint={
                detectedEmbed ? (
                  <span className="text-verified">
                    Recognized — will embed on your project page.
                  </span>
                ) : null
              }
            >
              <TextField
                value={draft.demoUrl}
                onChange={(e) => update("demoUrl", e.target.value)}
                placeholder="https://… or a Loom link"
                type="url"
              />
            </Field>
            <Field label="Repo URL" optional>
              <TextField
                value={draft.repoUrl}
                onChange={(e) => update("repoUrl", e.target.value)}
                placeholder="https://github.com/…"
                type="url"
              />
            </Field>
          </section>

          <section>
            <SectionLabel>Tech stack</SectionLabel>
            <ChipInput
              values={draft.techStack}
              onChange={(v) => update("techStack", v)}
              placeholder="react, postgres, swift… (Enter to add)"
            />
          </section>

          <section>
            <SectionLabel>Tags</SectionLabel>
            <TagPicker
              selected={draft.tagIds}
              onChange={(v) => update("tagIds", v)}
            />
          </section>

          <section>
            <SectionLabel>Collaborators</SectionLabel>
            <CollaboratorSearch
              collaborators={draft.collaborators}
              onChange={(v) => update("collaborators", v)}
              currentUserId={userId ?? ""}
            />
          </section>
        </div>
      </div>
    </AppShell>
  );
}

function DraftStatus({ savedAt }: { savedAt: number | null }) {
  if (!savedAt) return null;
  return (
    <span className="font-sans text-xs text-text-tertiary">
      Draft saved
    </span>
  );
}

function RestoreBanner({
  savedAt,
  onRestore,
  onDiscard,
}: {
  savedAt: number;
  onRestore: () => void;
  onDiscard: () => void;
}) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-sm rounded-md border border-border-light bg-card px-md py-sm">
      <span className="font-sans text-sm text-text-secondary">
        You have an unsaved draft from {formatRelative(savedAt)}.
      </span>
      <div className="flex items-center gap-sm">
        <button
          type="button"
          onClick={onDiscard}
          className="font-sans text-xs text-text-tertiary hover:text-text-primary"
        >
          Discard
        </button>
        <button
          type="button"
          onClick={onRestore}
          className="rounded-sm bg-accent px-sm py-1 font-sans text-xs text-white hover:bg-accent-hover"
        >
          Restore
        </button>
      </div>
    </div>
  );
}

function formatRelative(timestamp: number): string {
  const diffMs = Date.now() - timestamp;
  const mins = Math.floor(diffMs / 60000);
  if (mins < 1) return "just now";
  if (mins < 60) return `${mins}m ago`;
  const hours = Math.floor(mins / 60);
  if (hours < 24) return `${hours}h ago`;
  const days = Math.floor(hours / 24);
  return `${days}d ago`;
}

function SectionLabel({ children }: { children: React.ReactNode }) {
  return (
    <div className="mb-sm font-sans text-xs uppercase tracking-[0.18em] text-text-tertiary">
      {children}
    </div>
  );
}

function FormatButton({
  active,
  onClick,
  children,
}: {
  active: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`rounded-md border px-md py-sm font-sans text-sm transition ${
        active
          ? "border-accent bg-accent-soft text-accent"
          : "border-border bg-card text-text-secondary hover:border-text-tertiary"
      }`}
    >
      {children}
    </button>
  );
}

function dedupeFiles(files: File[]): File[] {
  const seen = new Set<string>();
  const out: File[] = [];
  for (const f of files) {
    const key = `${f.name}-${f.size}-${f.lastModified}`;
    if (seen.has(key)) continue;
    seen.add(key);
    out.push(f);
  }
  return out;
}

function ArrowLeftIcon() {
  return (
    <svg
      width="22"
      height="22"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.9"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      <path d="M15 18l-6-6 6-6" />
    </svg>
  );
}
