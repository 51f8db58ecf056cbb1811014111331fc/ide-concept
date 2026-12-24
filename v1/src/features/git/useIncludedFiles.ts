import { useAppSelector } from '@/app/hooks'
import { CHANGED_FILES } from '@/features/git/changes'

export function useIncludedFiles() {
  const excluded = useAppSelector((state) => state.git.excluded)
  return CHANGED_FILES.filter(({ path }) => !excluded.includes(path))
}
