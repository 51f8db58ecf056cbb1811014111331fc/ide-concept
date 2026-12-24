export function MatchedText({ text, query }: { text: string; query: string }) {
  const start = query ? text.toLowerCase().indexOf(query.toLowerCase()) : -1
  if (start < 0) return text
  const end = start + query.length
  return (
    <>
      {text.slice(0, start)}
      <span className="rounded-[3px] bg-primary/20 text-primary">{text.slice(start, end)}</span>
      {text.slice(end)}
    </>
  )
}
