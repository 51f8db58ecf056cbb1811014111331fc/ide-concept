import { createSlice, type PayloadAction } from '@reduxjs/toolkit'

export const explorerSlice = createSlice({
  name: 'explorer',
  initialState: { expanded: { src: true, test: true } as Record<string, boolean> },
  reducers: {
    toggleDir: (state, action: PayloadAction<string>) => {
      state.expanded[action.payload] = !state.expanded[action.payload]
    },
    collapseAll: (state) => {
      state.expanded = {}
    },
    expandAll: (state, action: PayloadAction<string[]>) => {
      state.expanded = Object.fromEntries(action.payload.map((p) => [p, true]))
    },
  },
})

export const explorerActions = explorerSlice.actions
