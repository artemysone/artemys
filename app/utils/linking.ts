export const WEB_BASE_URL = 'https://artemys.app';

export function profileUrl(handle: string): string {
  return `${WEB_BASE_URL}/${handle}`;
}

export function projectUrl(authorHandle: string, projectId: string): string {
  return `${WEB_BASE_URL}/${authorHandle}/${projectId}`;
}
