"use client";

import Link from "next/link";
import { useSearchParams } from "next/navigation";
import { useFormState, useFormStatus } from "react-dom";
import { AuthShell } from "@/components/AuthShell";
import { Button, Field, TextField } from "@/components/Field";
import { FormMessage } from "@/components/FormMessage";
import { signIn, type AuthState } from "../actions";

const initialState: AuthState = {};

export default function LoginPage() {
  const [state, formAction] = useFormState(signIn, initialState);
  const searchParams = useSearchParams();
  const searchError = searchParams.get("error") ?? undefined;
  const redirect = searchParams.get("redirect") ?? "/";

  return (
    <AuthShell
      title="Welcome back"
      subtitle="We’ll email you a sign-in link."
      footer={
        <>
          Don&apos;t have an account?{" "}
          <Link href="/signup" className="text-accent hover:text-accent-hover">
            Sign up
          </Link>
        </>
      }
    >
      <form action={formAction} className="space-y-md">
        <FormMessage error={searchError ?? state.error} info={state.info} />
        <input type="hidden" name="redirect" value={redirect} />

        <Field label="Email">
          <TextField
            name="email"
            type="email"
            autoComplete="email"
            required
            placeholder="you@example.com"
          />
        </Field>

        <SubmitButton />
      </form>
    </AuthShell>
  );
}

function SubmitButton() {
  const { pending } = useFormStatus();
  return (
    <Button type="submit" disabled={pending} className="w-full">
      {pending ? "Sending link…" : "Email me a sign-in link"}
    </Button>
  );
}
