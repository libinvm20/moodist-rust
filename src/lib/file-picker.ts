import { open } from '@tauri-apps/plugin-dialog';

export const AUDIO_EXTENSIONS = ['mp3', 'wav', 'ogg', 'm4a', 'flac', 'aac'];

export async function pickAudioFiles(): Promise<string[]> {
  const selection = await open({
    multiple: true,
    filters: [{ name: 'Audio', extensions: AUDIO_EXTENSIONS }],
  });

  if (!selection) return [];

  return Array.isArray(selection) ? selection : [selection];
}
