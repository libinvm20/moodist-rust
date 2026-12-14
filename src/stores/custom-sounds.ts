import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';

import { isTauri } from '@/helpers/path';
import { useSoundStore } from '@/stores/sound';

export interface CustomSound {
  category: string;
  id: string;
  label: string;
  path: string;
}

export interface ImportFileDraft {
  category: string;
  label: string;
  path: string;
}

export interface ImportResult {
  errors: string[];
  imported: CustomSound[];
}

interface CustomSoundsStore {
  importFiles: (files: ImportFileDraft[]) => Promise<ImportResult>;
  load: () => Promise<void>;
  loaded: boolean;
  removeSound: (id: string) => Promise<void>;
  sounds: CustomSound[];
  updateSound: (id: string, label: string, category: string) => Promise<void>;
}

export const useCustomSoundsStore = create<CustomSoundsStore>()((set, get) => ({
  loaded: false,
  sounds: [],

  async load() {
    if (!isTauri()) {
      set({ loaded: true });
      return;
    }

    try {
      const sounds = await invoke<CustomSound[]>('list_custom_sounds');

      useSoundStore.getState().syncSounds(sounds.map(sound => sound.id));
      set({ loaded: true, sounds });
    } catch (error) {
      // eslint-disable-next-line no-console
      console.error('Failed to load custom sounds:', error);
      set({ loaded: true });
    }
  },

  async importFiles(files) {
    const result = await invoke<ImportResult>('import_sounds', { files });

    useSoundStore
      .getState()
      .registerSounds(result.imported.map(sound => sound.id));
    set({ sounds: [...get().sounds, ...result.imported] });

    return result;
  },

  async updateSound(id, label, category) {
    await invoke('update_custom_sound', { category, id, label });

    set({
      sounds: get().sounds.map(sound =>
        sound.id === id ? { ...sound, category, label } : sound,
      ),
    });
  },

  async removeSound(id) {
    await invoke('delete_custom_sound', { id });

    useSoundStore.getState().removeSound(id);
    set({ sounds: get().sounds.filter(sound => sound.id !== id) });
  },
}));
