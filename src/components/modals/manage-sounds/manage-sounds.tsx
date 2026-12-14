import { useEffect, useState } from 'react';
import { BiTrash } from 'react-icons/bi/index';

import {
  Modal,
  ModalActions,
  ModalButton,
  ModalDescription,
  ModalHeader,
  ModalTitle,
} from '@/components/modal';

import { useSnackbar } from '@/contexts/snackbar';
import { useCustomSoundsStore } from '@/stores/custom-sounds';
import { useLibraryUiStore } from '@/stores/library-ui';
import { sounds as catalog } from '@/data/sounds';

import styles from './manage-sounds.module.css';

export function ManageSoundsModal() {
  const open = useLibraryUiStore(state => state.managerOpen);
  const close = useLibraryUiStore(state => state.closeManager);
  const customSounds = useCustomSoundsStore(state => state.sounds);
  const updateSound = useCustomSoundsStore(state => state.updateSound);
  const removeSound = useCustomSoundsStore(state => state.removeSound);
  const showSnackbar = useSnackbar();

  const [edits, setEdits] = useState<Record<string, string>>({});

  useEffect(() => {
    if (open) setEdits({});
  }, [open]);

  const labelOf = (id: string, fallback: string) => edits[id] ?? fallback;

  const commitLabel = async (
    id: string,
    label: string,
    category: string,
  ) => {
    const trimmed = label.trim();

    setEdits(previous => {
      const next = { ...previous };
      delete next[id];
      return next;
    });

    if (!trimmed) return;

    try {
      await updateSound(id, trimmed, category);
    } catch (error) {
      showSnackbar(`Could not update sound: ${error}`);
    }
  };

  const changeCategory = async (
    id: string,
    label: string,
    category: string,
  ) => {
    try {
      await updateSound(id, label, category);
    } catch (error) {
      showSnackbar(`Could not move sound: ${error}`);
    }
  };

  const remove = async (id: string, label: string) => {
    try {
      await removeSound(id);
      showSnackbar(`"${label}" deleted.`);
    } catch (error) {
      showSnackbar(`Could not delete sound: ${error}`);
    }
  };

  return (
    <Modal show={open} onClose={close}>
      <ModalHeader>
        <div>
          <ModalTitle>My sounds</ModalTitle>
          <ModalDescription>
            Rename, move to another category, or delete the sounds you added.
          </ModalDescription>
        </div>
      </ModalHeader>

      {customSounds.length ? (
        <div className={styles.list}>
          {customSounds.map(sound => (
            <div className={styles.row} key={sound.id}>
              <input
                aria-label="Sound name"
                className={styles.field}
                type="text"
                value={labelOf(sound.id, sound.label)}
                onBlur={event =>
                  commitLabel(sound.id, event.target.value, sound.category)
                }
                onChange={event =>
                  setEdits(previous => ({
                    ...previous,
                    [sound.id]: event.target.value,
                  }))
                }
                onKeyDown={event => {
                  if (event.key === 'Enter') event.currentTarget.blur();
                }}
              />
              <select
                aria-label="Category"
                className={styles.field}
                value={sound.category}
                onChange={event =>
                  changeCategory(
                    sound.id,
                    labelOf(sound.id, sound.label),
                    event.target.value,
                  )
                }
              >
                {catalog.categories.map(category => (
                  <option key={category.id} value={category.id}>
                    {category.title}
                  </option>
                ))}
              </select>
              <button
                aria-label={`Delete ${sound.label}`}
                className={styles.remove}
                type="button"
                onClick={() => remove(sound.id, sound.label)}
              >
                <BiTrash />
              </button>
            </div>
          ))}
        </div>
      ) : (
        <p className={styles.empty}>
          Nothing here yet. Add sounds from the menu, or drag & drop audio
          files into the window.
        </p>
      )}

      <ModalActions>
        <ModalButton type="button" variant="primary" onClick={close}>
          Done
        </ModalButton>
      </ModalActions>
    </Modal>
  );
}
