import { LuListMusic } from 'react-icons/lu/index';

import { Item } from '../item';

import { useLibraryUiStore } from '@/stores/library-ui';

export function ManageSounds() {
  const openManager = useLibraryUiStore(state => state.openManager);

  return <Item icon={<LuListMusic />} label="My Sounds" onClick={openManager} />;
}
