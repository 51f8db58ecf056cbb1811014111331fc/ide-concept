import { demoState, type Connection, type ModelStatus, type Theme } from '@/app/demoState'
import { editorActions } from '@/features/editor/slice'
import { createSlice, isAnyOf, type PayloadAction } from '@reduxjs/toolkit'

export type Layout = 'code' | 'split' | 'chat'

export const uiSlice = createSlice({
  name: 'ui',
  initialState: {
    ...demoState,
    layout: 'split' as Layout,
    fontSize: 13,
    lineNumbers: true,
    treeOpen: true,
    contextOpen: false,
    quickOpen: false,
    searchOpen: false,
    settingsOpen: false,
    agentsOpen: false,
  },
  reducers: {
    setLayout: (state, action: PayloadAction<Layout>) => {
      state.layout = action.payload
      state.quickOpen = false
    },
    setQuickOpen: (state, action: PayloadAction<boolean>) => {
      state.quickOpen = action.payload
      if (action.payload && state.layout === 'chat') state.layout = 'split'
    },
    showFiles: (state) => {
      if (state.layout === 'chat') state.layout = 'split'
    },
    toggleContext: (state) => {
      state.contextOpen = !state.contextOpen
    },
    toggleTree: (state) => {
      state.treeOpen = !state.treeOpen
    },
    setSearchOpen: (state, action: PayloadAction<boolean>) => {
      state.searchOpen = action.payload
    },
    setTheme: (state, action: PayloadAction<Theme>) => {
      state.theme = action.payload
    },
    setFontSize: (state, action: PayloadAction<number>) => {
      state.fontSize = action.payload
    },
    setLineNumbers: (state, action: PayloadAction<boolean>) => {
      state.lineNumbers = action.payload
    },
    setSettingsOpen: (state, action: PayloadAction<boolean>) => {
      state.settingsOpen = action.payload
    },
    setAgentsOpen: (state, action: PayloadAction<boolean>) => {
      state.agentsOpen = action.payload
    },
    openProject: (state) => {
      state.screen = 'workspace'
      state.onboarding = null
    },
    setOnboarding: (state, action: PayloadAction<number | null>) => {
      state.onboarding = action.payload
    },
    setConnection: (state, action: PayloadAction<Connection>) => {
      state.connection = action.payload
    },
    setModelStatus: (state, action: PayloadAction<ModelStatus>) => {
      state.modelStatus = action.payload
    },
    initGit: (state) => {
      state.gitRepo = true
    },
  },
  extraReducers: (builder) => {
    builder.addMatcher(isAnyOf(editorActions.openFile, editorActions.openSpecial), (state) => {
      state.quickOpen = false
      if (state.layout === 'chat') state.layout = 'split'
    })
  },
})

export const uiActions = uiSlice.actions
