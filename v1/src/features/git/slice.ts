import { createSlice, type PayloadAction } from '@reduxjs/toolkit'

type GitPhase = 'dirty' | 'committed' | 'pushing' | 'pushed' | 'clean'

export const gitSlice = createSlice({
  name: 'git',
  initialState: {
    phase: 'dirty' as GitPhase,
    sha: null as string | null,
    message: '',
    excluded: [] as string[],
  },
  reducers: {
    setMessage: (state, action: PayloadAction<string>) => {
      state.message = action.payload
    },
    toggleFile: (state, action: PayloadAction<string>) => {
      state.excluded = state.excluded.includes(action.payload)
        ? state.excluded.filter((path) => path !== action.payload)
        : [...state.excluded, action.payload]
    },
    commit: (state, action: PayloadAction<string>) => {
      state.phase = 'committed'
      state.sha = action.payload
    },
    startPush: (state) => {
      state.phase = 'pushing'
    },
    pushed: (state) => {
      state.phase = 'pushed'
    },
    settle: (state) => {
      if (state.phase === 'pushed') state.phase = 'clean'
    },
    undo: (state) => {
      state.phase = 'dirty'
      state.sha = null
    },
  },
})

export const gitActions = gitSlice.actions
