/**
 * Global State Management for Colladraw using Svelte stores
 */
import { writable, derived } from 'svelte/store';
import { Identity } from '@clockworklabs/spacetimedb-sdk';
import { DbConnection } from './module_bindings';

// Define the shape of our global state
export interface AppState {
  // Drawing state
  currentTool: 'pen' | 'eraser' | 'rectangle' | 'circle' | 'select';
  selectedColor: string;
  brushSize: number;
  isDrawing: boolean;
  selectedElements: string[];
  canvasZoom: number;
  canvasPosition: { x: number; y: number };
  collaborators: { id: string; name: string; color: string }[];
  undoStack: any[];
  redoStack: any[];
}

// Initial state
const initialState: AppState = {
  // Drawing state
  currentTool: 'pen',
  selectedColor: '#000000',
  brushSize: 2,
  isDrawing: false,
  selectedElements: [],
  canvasZoom: 1,
  canvasPosition: { x: 0, y: 0 },
  collaborators: [],
  undoStack: [],
  redoStack: []
};

// Create the main store
function createAppStore() {
  const { subscribe, set, update } = writable<AppState>(initialState);

  return {
    subscribe,
    set,
    update,
    // update: (values: Partial<AppState>) => update(state => ({ ...state, ...values })),
    reset: () => set(initialState),
  };
}

export const appStore = createAppStore();
