import type { InputHTMLAttributes, ReactNode, TextareaHTMLAttributes } from "react";

type FieldProps = {
  label: string;
  optional?: boolean;
  hint?: ReactNode;
  error?: string;
  children: ReactNode;
};

export function Field({ label, optional, hint, error, children }: FieldProps) {
  return (
    <label className="block space-y-xs">
      <span className="flex items-baseline gap-xs font-sans text-sm font-medium text-text-primary">
        {label}
        {optional ? (
          <span className="text-text-tertiary font-normal">(optional)</span>
        ) : null}
      </span>
      {children}
      {hint ? <div className="text-[13px] font-sans">{hint}</div> : null}
      {error ? (
        <div className="text-[13px] font-sans text-accent">{error}</div>
      ) : null}
    </label>
  );
}

const inputClass =
  "w-full rounded-[10px] border-[1.5px] border-border bg-input px-md py-[14px] font-sans text-base text-text-primary placeholder:text-text-tertiary outline-none transition focus:border-accent focus:bg-card";

export function TextField(props: InputHTMLAttributes<HTMLInputElement>) {
  const { className = "", ...rest } = props;
  return <input className={`${inputClass} ${className}`.trim()} {...rest} />;
}

export function TextArea(props: TextareaHTMLAttributes<HTMLTextAreaElement>) {
  const { className = "", ...rest } = props;
  return (
    <textarea
      className={`${inputClass} min-h-[96px] resize-y leading-relaxed ${className}`.trim()}
      {...rest}
    />
  );
}

type ButtonProps = {
  type?: "button" | "submit";
  onClick?: () => void;
  disabled?: boolean;
  variant?: "primary" | "ghost";
  children: ReactNode;
  className?: string;
};

export function Button({
  type = "button",
  onClick,
  disabled,
  variant = "primary",
  children,
  className = "",
}: ButtonProps) {
  const base =
    "inline-flex items-center justify-center rounded-md px-lg py-[14px] font-display text-base transition disabled:opacity-60 disabled:cursor-not-allowed";
  const variants = {
    primary:
      "bg-accent text-white hover:bg-accent-hover active:bg-accent-hover",
    ghost:
      "bg-transparent text-text-secondary hover:text-text-primary",
  };
  return (
    <button
      type={type}
      onClick={onClick}
      disabled={disabled}
      className={`${base} ${variants[variant]} ${className}`.trim()}
    >
      {children}
    </button>
  );
}
