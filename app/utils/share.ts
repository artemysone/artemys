import { Share } from 'react-native';
import { projectUrl, profileUrl } from './linking';

function shareMessage(message: string, title?: string) {
  return Share.share(title ? { title, message } : { message });
}

export async function shareProfileWithLink(name: string, handle: string) {
  try {
    await shareMessage(`Check out ${name} (@${handle}) on Artemys\n${profileUrl(handle)}`);
  } catch {}
}

export async function shareProject(title: string, authorHandle: string, projectId: string) {
  try {
    await shareMessage(
      `Check out "${title}" by @${authorHandle} on Artemys\n${projectUrl(authorHandle, projectId)}`,
      title,
    );
  } catch {}
}
