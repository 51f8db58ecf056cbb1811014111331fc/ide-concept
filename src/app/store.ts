import { uiSlice } from '@/app/uiSlice'
import { agentsSlice } from '@/features/agents/agentsSlice'
import { skillsSlice } from '@/features/agents/skillsSlice'
import { sessionSlice } from '@/features/chat/slice'
import { editorSlice } from '@/features/editor/slice'
import { explorerSlice } from '@/features/explorer/slice'
import { gitSlice } from '@/features/git/slice'
import { configureStore } from '@reduxjs/toolkit'

export const store = configureStore({
  reducer: {
    ui: uiSlice.reducer,
    explorer: explorerSlice.reducer,
    editor: editorSlice.reducer,
    session: sessionSlice.reducer,
    git: gitSlice.reducer,
    skills: skillsSlice.reducer,
    agents: agentsSlice.reducer,
  },
})

export type RootState = ReturnType<typeof store.getState>

export type AppDispatch = typeof store.dispatch
