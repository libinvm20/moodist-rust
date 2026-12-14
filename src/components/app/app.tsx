import { useMemo, useEffect, useRef } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { BiSolidHeart } from 'react-icons/bi/index';
import { Howler } from 'howler';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { invoke } from '@tauri-apps/api/core';
import {
  isPermissionGranted,
  requestPermission,
} from '@tauri-apps/plugin-notification';

import { useSoundStore } from '@/stores/sound';
import { useCustomSoundsStore } from '@/stores/custom-sounds';
import { useLibraryUiStore } from '@/stores/library-ui';

import { Container } from '@/components/container';
import { StoreConsumer } from '@/components/store-consumer';
import { Buttons } from '@/components/buttons';
import { Categories } from '@/components/categories';
import { SoundSearch } from '@/components/sound-search/sound-search';
import { Toolbar } from '@/components/toolbar';
import { SnackbarProvider } from '@/contexts/snackbar';
import { MediaControls } from '@/components/media-controls';
import { ImportSoundsModal } from '@/components/modals/import-sounds';
import { ManageSoundsModal } from '@/components/modals/manage-sounds';

import { useExternalLinks } from '@/hooks/use-external-links';
import { useSoundCatalog } from '@/hooks/use-sound-catalog';

import { isAndroid, isTauri } from '@/helpers/path';

import { FADE_OUT } from '@/constants/events';

import type { Sound } from '@/data/types';
import { subscribe } from '@/lib/event';

export function App() {
  useExternalLinks();

  const categories = useSoundCatalog();

  const loadCustomSounds = useCustomSoundsStore(state => state.load);
  const openImport = useLibraryUiStore(state => state.openImport);

  const favorites = useSoundStore(useShallow(state => state.getFavorites()));
  const pause = useSoundStore(state => state.pause);
  const lock = useSoundStore(state => state.lock);
  const unlock = useSoundStore(state => state.unlock);
  const isPlaying = useSoundStore(state => state.isPlaying);
  const anySelected = useSoundStore(state => !state.noSelected());
  const serviceRunning = useRef(false);

  useEffect(() => {
    loadCustomSounds();
  }, [loadCustomSounds]);

  useEffect(() => {
    if (!isTauri() || isAndroid()) return;

    const unlisten = getCurrentWebview().onDragDropEvent(event => {
      if (event.payload.type === 'drop') {
        const paths = event.payload.paths;

        if (paths.length) openImport(paths);
      }
    });

    return () => {
      unlisten.then(callback => callback());
    };
  }, [openImport]);

  useEffect(() => {
    if (!isTauri() || !isAndroid()) return;

    const shouldRun = isPlaying && anySelected;

    if (shouldRun && !serviceRunning.current) {
      serviceRunning.current = true;

      (async () => {
        try {
          if (!(await isPermissionGranted())) await requestPermission();
          await invoke('start_playback_service', { title: 'Moodist' });
        } catch (error) {
          // eslint-disable-next-line no-console
          console.error('Could not start playback service:', error);
        }
      })();
    } else if (!shouldRun && serviceRunning.current) {
      serviceRunning.current = false;
      invoke('stop_playback_service').catch(() => {});
    }
  }, [isPlaying, anySelected]);

  const favoriteSounds = useMemo(() => {
    const favoriteSounds = categories
      .map(category => category.sounds)
      .flat()
      .filter(sound => favorites.includes(sound.id));

    /**
     * Reorder based on the order of favorites
     */
    return favorites.map(favorite =>
      favoriteSounds.find(sound => sound.id === favorite),
    );
  }, [favorites, categories]);

  useEffect(() => {
    const onChange = () => {
      const { ctx } = Howler;

      if (ctx && !document.hidden) {
        setTimeout(() => {
          ctx.resume();
        }, 100);
      }
    };

    document.addEventListener('visibilitychange', onChange, false);

    return () => document.removeEventListener('visibilitychange', onChange);
  }, []);

  useEffect(() => {
    const unsubscribe = subscribe(FADE_OUT, (e: { duration: number }) => {
      lock();

      setTimeout(() => {
        pause();
        unlock();
      }, e.duration);
    });

    return unsubscribe;
  }, [pause, lock, unlock]);

  const allCategories = useMemo(() => {
    const favorites = [];

    if (favoriteSounds.length) {
      favorites.push({
        icon: <BiSolidHeart />,
        id: 'favorites',
        sounds: favoriteSounds as Array<Sound>,
        title: 'Favorites',
      });
    }

    return [...favorites, ...categories];
  }, [favoriteSounds, categories]);

  return (
    <SnackbarProvider>
      <StoreConsumer>
        <MediaControls />
        <Container>
          <div id="app" />
          <Buttons />
          <Categories categories={allCategories} />
        </Container>

        <Toolbar />
        <SoundSearch />
        <ImportSoundsModal />
        <ManageSoundsModal />
      </StoreConsumer>
    </SnackbarProvider>
  );
}
