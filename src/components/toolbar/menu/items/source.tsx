import { LuGithub } from 'react-icons/lu/index';

import { Item } from '../item';

export function Source() {
  return (
    <Item
      href="https://github.com/libinvm20/moodist-rust"
      icon={<LuGithub />}
      label="Source Code"
    />
  );
}
