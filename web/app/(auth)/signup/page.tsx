"use client";

import Link from "next/link";
import { useSearchParams } from "next/navigation";
import { useState } from "react";
import { useFormState, useFormStatus } from "react-dom";
import { AuthShell } from "@/components/AuthShell";
import { Button, Field, TextArea, TextField } from "@/components/Field";
import { FormMessage } from "@/components/FormMessage";
import { HandleField, type HandleStatus } from "@/components/HandleField";
import { createClient } from "@/lib/supabase/client";
import { isEmailValid } from "@/lib/validation";
import { signUp, type AuthState } from "../actions";

const initialState: AuthState = {};

export default function SignupPage() {
  const searchParams = useSearchParams();
  const [step, setStep] = useState<1 | 2>(1);
  const redirect = searchParams.get("redirect") ?? "/onboarding/avatar";

  const [email, setEmail] = useState("");
  const [stepOneError, setStepOneError] = useState<string | null>(null);

  const [name, setName] = useState("");
  const [handle, setHandle] = useState("");
  const [handleStatus, setHandleStatus] = useState<HandleStatus>("idle");
  const [bio, setBio] = useState("");

  const [state, formAction] = useFormState(signUp, initialState);

  const onContinue = () => {
    setStepOneError(null);
    if (!isEmailValid(email))
      return setStepOneError("Enter a valid email address.");
    setStep(2);
  };

  const checkAvailable = async (next: string) => {
    const supabase = createClient();
    const { count, error } = await supabase
      .from("profiles")
      .select("id", { count: "exact", head: true })
      .eq("handle", next);
    if (error) throw error;
    return (count ?? 0) === 0;
  };

  if (state.info) {
    return (
      <AuthShell
        title="Check your email"
        subtitle="Your sign-in link is on the way."
        footer={
          <Link href="/login" className="text-accent hover:text-accent-hover">
            Back to sign in
          </Link>
        }
      >
        <FormMessage info={state.info} />
      </AuthShell>
    );
  }

  return (
    <AuthShell
      title={step === 1 ? "Create your account" : "Set up your profile"}
      subtitle={
        step === 1
          ? "We’ll email you a sign-in link."
          : "How others will find you."
      }
      step={{ current: step, total: 2 }}
      footer={
        <>
          Already have an account?{" "}
          <Link href="/login" className="text-accent hover:text-accent-hover">
            Sign in
          </Link>
        </>
      }
    >
      {step === 1 ? (
        <div className="space-y-md">
          <FormMessage error={stepOneError ?? undefined} />
          <Field label="Email">
            <TextField
              type="email"
              autoComplete="email"
              value={email}
              onChange={(e) => setEmail(e.target.value)}
              placeholder="you@example.com"
              autoFocus
            />
          </Field>
          <Button onClick={onContinue} className="w-full">
            Continue
          </Button>
        </div>
      ) : (
        <form action={formAction} className="space-y-md">
          <FormMessage error={state.error} />

          <input type="hidden" name="redirect" value={redirect} />
          <input type="hidden" name="email" value={email} />
          <input type="hidden" name="handle" value={handle} />

          <Field label="Name">
            <TextField
              name="name"
              autoComplete="name"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="Your full name"
              autoFocus
            />
          </Field>

          <HandleField
            value={handle}
            onChange={(next, status) => {
              setHandle(next);
              setHandleStatus(status);
            }}
            checkAvailable={checkAvailable}
          />

          <Field label="Bio" optional>
            <TextArea
              name="bio"
              value={bio}
              onChange={(e) => setBio(e.target.value)}
              placeholder="What are you building?"
              rows={3}
            />
          </Field>

          <div className="flex items-center gap-md pt-xs">
            <Button variant="ghost" onClick={() => setStep(1)}>
              Back
            </Button>
            <CreateAccountButton handleStatus={handleStatus} />
          </div>
        </form>
      )}
    </AuthShell>
  );
}

function CreateAccountButton({ handleStatus }: { handleStatus: HandleStatus }) {
  const { pending } = useFormStatus();
  const disabled =
    pending || handleStatus === "checking" || handleStatus === "taken" ||
    handleStatus === "invalid" || handleStatus === "idle";
  return (
    <Button type="submit" disabled={disabled} className="flex-1">
      {pending ? "Sending link…" : "Send sign-in link"}
    </Button>
  );
}
