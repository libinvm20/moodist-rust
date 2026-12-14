import { useEffect } from 'react';
import { openUrl } from '@tauri-apps/plugin-opener';

import { isTauri } from '@/helpers/path';

/**
 * In the desktop app, links to the outside world must open in the user's
 * default browser instead of navigating the app's webview away from Moodist.
 */
export function useExternalLinks() {
  useEffect(() => {
    if (!isTauri()) return;

    const onClick = (event: MouseEvent) => {
      const target = event.target as HTMLElement | null;
      const anchor = target?.closest('a');
      const href = anchor?.href;

      if (!href || !/^https?:/i.test(href)) return;

      event.preventDefault();
      openUrl(href);
    };

    document.addEventListener('click', onClick, true);

    return () => document.removeEventListener('click', onClick, true);
  }, []);
}
