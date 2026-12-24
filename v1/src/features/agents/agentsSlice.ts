import { sampleAgents, sampleProjects } from '@/features/agents/data'
import type { Agent } from '@/features/agents/types'
import { createSlice, type PayloadAction } from '@reduxjs/toolkit'

export const agentsSlice = createSlice({
  name: 'agents',
  initialState: { list: sampleAgents, projects: sampleProjects },
  reducers: {
    add: (state, action: PayloadAction<Agent>) => {
      state.list.push(action.payload)
    },
    remove: (state, action: PayloadAction<string>) => {
      state.list = state.list.filter(({ id }) => id !== action.payload)
    },
    update: (state, action: PayloadAction<{ id: string; patch: Partial<Agent> }>) => {
      const item = state.list.find(({ id }) => id === action.payload.id)
      if (item) Object.assign(item, action.payload.patch)
    },
    addProject: (state, action: PayloadAction<string>) => {
      const path = action.payload
      const name = path.split('/').pop()
      if (name && !state.projects.some((project) => project.name === name))
        state.projects.push({ name, path })
    },
  },
})

export const agentActions = agentsSlice.actions
