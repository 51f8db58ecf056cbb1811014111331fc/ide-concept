interface Placed {
  personal: boolean
  projects: string[]
}

export interface Skill extends Placed {
  id: string
  name: string
  when: string
  on: boolean
  instructions: string
}

export type Thinking = 'low' | 'medium' | 'high'

export type Access = 'Ask first' | 'Allow' | 'Never'

export interface Agent extends Placed {
  id: string
  name: string
  when: string
  on: boolean
  instructions: string
  skills: string[]
  model: string
  thinking: Thinking
  canEdit: Access
  canRun: Access
}
