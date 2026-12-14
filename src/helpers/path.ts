export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export function getAssetPath(relativePath: string): string {
  const withoutLeadingSlash = relativePath.replace(/^\/+/, '');

  /*
   * Desktop app: sounds are served by the `moodist://` protocol from the
   * bundled resources (see src-tauri/src/lib.rs), not by the web server.
   */
  if (isTauri()) {
    return `moodist://localhost/${withoutLeadingSlash}`;
  }

  const baseURL = import.meta.env.BASE_URL;
  const withoutTrailingSlash = baseURL.replace(/\/+$/, '');

  return `${withoutTrailingSlash}/${withoutLeadingSlash}`;
}
