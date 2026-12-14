import { create } from 'zustand';

interface LibraryUiStore {
  closeImport: () => void;
  closeManager: () => void;
  importOpen: boolean;
  managerOpen: boolean;
  openImport: (paths?: string[]) => void;
  openManager: () => void;
  pendingPaths: string[];
}

export const useLibraryUiStore = create<LibraryUiStore>()(set => ({
  importOpen: false,
  managerOpen: false,
  pendingPaths: [],

  closeImport: () => set({ importOpen: false, pendingPaths: [] }),
  closeManager: () => set({ managerOpen: false }),
  openImport: (paths = []) => set({ importOpen: true, pendingPaths: paths }),
  openManager: () => set({ managerOpen: true }),
}));
