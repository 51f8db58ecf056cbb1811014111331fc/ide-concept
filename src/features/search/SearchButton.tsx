import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { IconButton } from '@/shared/ui/IconButton'
import { Search } from 'lucide-react'

export function SearchButton() {
  const dispatch = useAppDispatch()
  const open = useAppSelector((state) => state.ui.searchOpen)
  return (
    <IconButton
      size="icon-xs"
      label="Search"
      active={open}
      className="mr-0.5 rounded-md"
      onClick={() => dispatch(uiActions.setSearchOpen(true))}
    >
      <Search />
    </IconButton>
  )
}
