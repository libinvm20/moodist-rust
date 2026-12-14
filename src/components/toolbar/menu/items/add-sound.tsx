import { LuPlus } from 'react-icons/lu/index';

import { Item } from '../item';

import { pickAudioFiles } from '@/lib/file-picker';
import { useLibraryUiStore } from '@/stores/library-ui';

export function AddSound() {
  const openImport = useLibraryUiStore(state => state.openImport);

  return (
    <Item
      icon={<LuPlus />}
      label="Add Sound"
      onClick={async () => {
        const paths = await pickAudioFiles();

        if (paths.length) openImport(paths);
      }}
    />
  );
}
