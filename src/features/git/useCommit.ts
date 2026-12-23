import { useAppDispatch } from '@/app/hooks'
import { gitActions } from '@/features/git/slice'

export const PUSH_MS = 1600

const PUSHED_MS = 3000

const newSha = () => Math.random().toString(16).slice(2, 9)

export function useCommit() {
  const dispatch = useAppDispatch()
  const push = () => {
    dispatch(gitActions.startPush())
    setTimeout(() => {
      dispatch(gitActions.pushed())
      setTimeout(() => dispatch(gitActions.settle()), PUSHED_MS)
    }, PUSH_MS)
  }
  return {
    commit: () => dispatch(gitActions.commit(newSha())),
    commitAndPush: () => {
      dispatch(gitActions.commit(newSha()))
      push()
    },
    push,
  }
}
