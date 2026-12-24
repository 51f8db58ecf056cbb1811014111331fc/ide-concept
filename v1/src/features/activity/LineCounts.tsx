export function LineCounts({ add, del }: { add?: number; del?: number }) {
  return (
    <>
      <span className="text-added">+{add}</span>
      {!!del && <span className="text-deleted">−{del}</span>}
    </>
  )
}
