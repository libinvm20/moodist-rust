import { useCallback, useEffect, useState } from 'react';
import { IoClose } from 'react-icons/io5/index';

import {
  Modal,
  ModalActions,
  ModalButton,
  ModalDescription,
  ModalHeader,
  ModalTitle,
} from '@/components/modal';

import { useSnackbar } from '@/contexts/snackbar';
import { pickAudioFiles } from '@/lib/file-picker';
import { isAndroid } from '@/helpers/path';
import { useCustomSoundsStore } from '@/stores/custom-sounds';
import { useLibraryUiStore } from '@/stores/library-ui';
import { sounds as catalog } from '@/data/sounds';

import styles from './import-sounds.module.css';

interface Draft {
  category: string;
  label: string;
  path: string;
}

function labelFromPath(path: string) {
  if (path.startsWith('content://')) return 'Imported sound';

  const name = path.split(/[\\/]/).pop() || path;

  return name.replace(/\.[^.]+$/, '');
}

function toDraft(path: string): Draft {
  return { category: 'nature', label: labelFromPath(path), path };
}

export function ImportSoundsModal() {
  const open = useLibraryUiStore(state => state.importOpen);
  const pendingPaths = useLibraryUiStore(state => state.pendingPaths);
  const close = useLibraryUiStore(state => state.closeImport);
  const importFiles = useCustomSoundsStore(state => state.importFiles);
  const showSnackbar = useSnackbar();

  const [drafts, setDrafts] = useState<Draft[]>([]);
  const [importing, setImporting] = useState(false);

  const addPaths = useCallback((paths: string[]) => {
    setDrafts(previous => {
      const existing = new Set(previous.map(draft => draft.path));

      return [
        ...previous,
        ...paths.filter(path => !existing.has(path)).map(toDraft),
      ];
    });
  }, []);

  useEffect(() => {
    if (!open) return;

    setDrafts(pendingPaths.map(toDraft));
  }, [open, pendingPaths]);

  const patch = (index: number, values: Partial<Draft>) => {
    setDrafts(previous =>
      previous.map((draft, draftIndex) =>
        draftIndex === index ? { ...draft, ...values } : draft,
      ),
    );
  };

  const handleImport = async () => {
    if (!drafts.length || importing) return;

    setImporting(true);

    try {
      const result = await importFiles(drafts);
      const count = result.imported.length;
      const messages = [];

      if (count) {
        messages.push(`${count} sound${count === 1 ? '' : 's'} imported.`);
      }

      messages.push(...result.errors);

      if (messages.length) showSnackbar(messages.join(' '), 8000);

      if (count) close();
    } catch (error) {
      showSnackbar(`Could not import sounds: ${error}`);
    } finally {
      setImporting(false);
    }
  };

  return (
    <Modal show={open} onClose={close}>
      <ModalHeader>
        <div>
          <ModalTitle>Add your own sounds</ModalTitle>
          <ModalDescription>
            Files are copied into the app data folder and appear next to the
            built-in sounds in the category you choose.
          </ModalDescription>
        </div>
      </ModalHeader>

      {drafts.length ? (
        <div className={styles.list}>
          {drafts.map((draft, index) => (
            <div className={styles.row} key={draft.path}>
              <input
                aria-label="Sound name"
                className={styles.field}
                type="text"
                value={draft.label}
                onChange={event => patch(index, { label: event.target.value })}
              />
              <select
                aria-label="Category"
                className={styles.field}
                value={draft.category}
                onChange={event =>
                  patch(index, { category: event.target.value })
                }
              >
                {catalog.categories.map(category => (
                  <option key={category.id} value={category.id}>
                    {category.title}
                  </option>
                ))}
              </select>
              <button
                aria-label="Remove file"
                className={styles.remove}
                type="button"
                onClick={() =>
                  setDrafts(previous =>
                    previous.filter((_, draftIndex) => draftIndex !== index),
                  )
                }
              >
                <IoClose />
              </button>
            </div>
          ))}
        </div>
      ) : (
        <p className={styles.empty}>
          No files selected. Choose some audio files
          {!isAndroid() && ', or drag & drop them into the window'}.
        </p>
      )}

      <ModalActions>
        <ModalButton
          type="button"
          onClick={async () => addPaths(await pickAudioFiles())}
        >
          Choose files
        </ModalButton>
        <ModalButton type="button" onClick={close}>
          Cancel
        </ModalButton>
        <ModalButton
          disabled={!drafts.length || importing}
          type="button"
          variant="primary"
          onClick={handleImport}
        >
          Import
        </ModalButton>
      </ModalActions>
    </Modal>
  );
}
