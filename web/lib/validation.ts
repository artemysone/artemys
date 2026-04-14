export const MIN_HANDLE_LENGTH = 3;
export const MAX_HANDLE_LENGTH = 30;
export const HANDLE_RULE_MESSAGE = `Handle must be ${MIN_HANDLE_LENGTH}-${MAX_HANDLE_LENGTH} lowercase letters, numbers, or underscores.`;
export const HANDLE_REGEX = new RegExp(
  `^[a-z0-9_]{${MIN_HANDLE_LENGTH},${MAX_HANDLE_LENGTH}}$`,
);

export function normalizeHandle(value: string): string {
  return value
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9_]/g, "")
    .slice(0, MAX_HANDLE_LENGTH);
}

export function isHandleValid(handle: string): boolean {
  return HANDLE_REGEX.test(handle);
}

export function hasMinimumHandleLength(handle: string): boolean {
  return handle.length >= MIN_HANDLE_LENGTH;
}

export function isEmailValid(value: string): boolean {
  const trimmed = value.trim();
  if (!trimmed) return false;
  return /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(trimmed);
}

export const MIN_PASSWORD_LENGTH = 6;

export function isPasswordValid(password: string): boolean {
  return password.length >= MIN_PASSWORD_LENGTH;
}
