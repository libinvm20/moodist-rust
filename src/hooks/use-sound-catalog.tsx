import { useMemo } from 'react';
import { IoMusicalNotes } from 'react-icons/io5/index';
import { convertFileSrc } from '@tauri-apps/api/core';

import { sounds as catalog } from '@/data/sounds';
import { isTauri } from '@/helpers/path';
import { useCustomSoundsStore } from '@/stores/custom-sounds';

import type { Categories, Sound } from '@/data/types';

/**
 * The built-in sound catalog merged with the sounds the user imported.
 */
export function useSoundCatalog(): Categories {
  const customSounds = useCustomSoundsStore(state => state.sounds);

  return useMemo(() => {
    if (!customSounds.length) return catalog.categories;

    const byCategory: Record<string, Sound[]> = {};

    customSounds.forEach(sound => {
      (byCategory[sound.category] ||= []).push({
        icon: <IoMusicalNotes />,
        id: sound.id,
        label: sound.label,
        src: isTauri() ? convertFileSrc(sound.path) : sound.path,
      });
    });

    return catalog.categories.map(category => ({
      ...category,
      sounds: [...category.sounds, ...(byCategory[category.id] || [])],
    }));
  }, [customSounds]);
}
