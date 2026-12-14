export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export function isAndroid(): boolean {
  return (
    typeof navigator !== 'undefined' &&
    navigator.userAgent.toLowerCase().includes('android')
  );
}

export function getAssetPath(relativePath: string): string {
  const baseURL = import.meta.env.BASE_URL;
  const withoutTrailingSlash = baseURL.replace(/\/+$/, '');
  const withoutLeadingSlash = relativePath.replace(/^\/+/, '');

  return `${withoutTrailingSlash}/${withoutLeadingSlash}`;
}
