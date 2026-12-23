import { sampleSkills } from '@/features/agents/data'
import type { Skill } from '@/features/agents/types'
import { createSlice, type PayloadAction } from '@reduxjs/toolkit'

export const skillsSlice = createSlice({
  name: 'skills',
  initialState: { list: sampleSkills },
  reducers: {
    add: (state, action: PayloadAction<Skill>) => {
      state.list.push(action.payload)
    },
    remove: (state, action: PayloadAction<string>) => {
      state.list = state.list.filter(({ id }) => id !== action.payload)
    },
    update: (state, action: PayloadAction<{ id: string; patch: Partial<Skill> }>) => {
      const item = state.list.find(({ id }) => id === action.payload.id)
      if (item) Object.assign(item, action.payload.patch)
    },
  },
})

export const skillActions = skillsSlice.actions
