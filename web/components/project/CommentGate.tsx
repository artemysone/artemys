import Link from "next/link";

type Props = {
  /** Full path to redirect back to after signup, e.g. "/jeff/a3f9b8c2". */
  redirectTo: string;
};

export function CommentGate({ redirectTo }: Props) {
  const href = `/signup?redirect=${encodeURIComponent(redirectTo)}`;
  return (
    <Link
      href={href}
      className="block rounded-md bg-input border border-border p-md hover:border-accent transition-colors"
    >
      <div className="flex items-center justify-between">
        <span className="font-sans text-sm text-text-secondary">
          Sign up to leave a comment
        </span>
        <span className="font-sans text-sm font-medium text-accent">
          Join Artemys →
        </span>
      </div>
    </Link>
  );
}
