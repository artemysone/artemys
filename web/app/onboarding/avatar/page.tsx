"use client";

import Link from "next/link";
import { useRef, useState } from "react";
import { useFormState, useFormStatus } from "react-dom";
import { AuthShell } from "@/components/AuthShell";
import { Button } from "@/components/Field";
import { FormMessage } from "@/components/FormMessage";
import { uploadAvatar, type AvatarState } from "./actions";

const initialState: AvatarState = {};

export default function AvatarOnboardingPage() {
  const [state, formAction] = useFormState(uploadAvatar, initialState);
  const [preview, setPreview] = useState<string | null>(null);
  const fileRef = useRef<HTMLInputElement>(null);

  return (
    <AuthShell
      title="Add a profile photo"
      subtitle="A face makes your work memorable. You can skip for now."
      footer={
        <Link href="/feed" className="text-text-secondary hover:text-text-primary">
          Skip for now →
        </Link>
      }
    >
      <form action={formAction} className="space-y-lg">
        <FormMessage error={state.error} />

        <div className="flex flex-col items-center gap-md">
          <button
            type="button"
            onClick={() => fileRef.current?.click()}
            className="group relative h-36 w-36 overflow-hidden rounded-full border-2 border-dashed border-border bg-input transition hover:border-accent"
          >
            {preview ? (
              // eslint-disable-next-line @next/next/no-img-element
              <img
                src={preview}
                alt="Avatar preview"
                className="h-full w-full object-cover"
              />
            ) : (
              <span className="flex h-full w-full items-center justify-center font-sans text-sm text-text-tertiary group-hover:text-accent">
                Choose photo
              </span>
            )}
          </button>
          <p className="font-sans text-xs text-text-tertiary">
            JPG, PNG, WEBP, or GIF · up to 5 MB
          </p>
        </div>

        <input
          ref={fileRef}
          name="avatar"
          type="file"
          accept="image/jpeg,image/png,image/webp,image/gif"
          className="hidden"
          onChange={(e) => {
            const file = e.target.files?.[0];
            if (!file) {
              setPreview(null);
              return;
            }
            const reader = new FileReader();
            reader.onload = () => setPreview(String(reader.result));
            reader.readAsDataURL(file);
          }}
        />

        <SaveButton hasFile={!!preview} />
      </form>
    </AuthShell>
  );
}

function SaveButton({ hasFile }: { hasFile: boolean }) {
  const { pending } = useFormStatus();
  return (
    <Button type="submit" disabled={pending || !hasFile} className="w-full">
      {pending ? "Uploading…" : "Save and continue"}
    </Button>
  );
}
