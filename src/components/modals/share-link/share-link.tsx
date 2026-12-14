import { useMemo, useState } from 'react';
import { IoCopyOutline, IoCheckmark } from 'react-icons/io5/index';

import {
  Modal,
  ModalActions,
  ModalButton,
  ModalDescription,
  ModalHeader,
  ModalTitle,
} from '@/components/modal';

import { useCopy } from '@/hooks/use-copy';
import { useSoundStore } from '@/stores/sound';
import { useSnackbar } from '@/contexts/snackbar';

import styles from './share-link.module.css';

interface ShareLinkModalProps {
  onClose: () => void;
  show: boolean;
}

function decodeShareCode(input: string): Record<string, number> | null {
  const trimmed = input.trim();

  if (!trimmed) return null;

  const code = trimmed.includes('share=')
    ? trimmed.split('share=').pop() || ''
    : trimmed;

  try {
    const parsed = JSON.parse(decodeURIComponent(code));

    if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
      return null;
    }

    const result: Record<string, number> = {};

    Object.entries(parsed).forEach(([id, value]) => {
      if (typeof value === 'number' && Number.isFinite(value)) {
        result[id] = Math.min(1, Math.max(0, value));
      }
    });

    return Object.keys(result).length ? result : null;
  } catch {
    return null;
  }
}

export function ShareLinkModal({ onClose, show }: ShareLinkModalProps) {
  const [importCode, setImportCode] = useState('');
  const sounds = useSoundStore(state => state.sounds);
  const override = useSoundStore(state => state.override);
  const { copy, copying } = useCopy();
  const showSnackbar = useSnackbar();

  const selected = useMemo(() => {
    return Object.keys(sounds)
      .map(sound => ({
        id: sound,
        isSelected: sounds[sound].isSelected,
        volume: sounds[sound].volume.toFixed(2),
      }))
      .filter(sound => sound.isSelected);
  }, [sounds, JSON.stringify(sounds)]); // eslint-disable-line

  const code = useMemo(() => {
    const object: Record<string, number> = {};

    selected.forEach(sound => {
      object[sound.id] = Number(sound.volume);
    });

    return encodeURIComponent(JSON.stringify(object));
  }, [selected]);

  const handleImport = () => {
    const parsed = decodeShareCode(importCode);

    if (!parsed) {
      showSnackbar('That share code is not valid.');
      return;
    }

    override(parsed);
    setImportCode('');
    onClose();
    showSnackbar('Done! You can now play the new selection.');
  };

  return (
    <Modal show={show} onClose={onClose}>
      <ModalHeader>
        <div>
          <ModalTitle>Share your sound selection!</ModalTitle>
          <ModalDescription>
            Copy the code below and send it to the person you want to share your
            selection with, or paste a code you received to import it.
          </ModalDescription>
        </div>
      </ModalHeader>
      <div className={styles.stack}>
        <div className={styles.inputWrapper}>
          <input readOnly type="text" value={code} />
          <button aria-label="Copy share code" onClick={() => copy(code)}>
            {copying ? <IoCheckmark /> : <IoCopyOutline />}
          </button>
        </div>
        <div className={styles.inputWrapper}>
          <input
            placeholder="Paste a share code here..."
            type="text"
            value={importCode}
            onChange={event => setImportCode(event.target.value)}
            onKeyDown={event => {
              if (event.key === 'Enter') handleImport();
            }}
          />
        </div>
      </div>
      <ModalActions>
        <ModalButton onClick={onClose}>Cancel</ModalButton>
        <ModalButton
          disabled={!importCode.trim()}
          variant="primary"
          onClick={handleImport}
        >
          Import
        </ModalButton>
      </ModalActions>
    </Modal>
  );
}
