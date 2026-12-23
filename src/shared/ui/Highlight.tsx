const TOKENS = [
  ['syn-c', /\/\/.*$|^\s*#.*$/],
  ['syn-s', /'[^']*'|"[^"]*"|`[^`]*`/],
  [
    'syn-k',
    /\b(?:import|from|export|const|let|async|await|return|if|throw|new|class|private|readonly|null|this|describe|it|expect|true|false|type|interface|extends|function|name|on|jobs)\b/,
  ],
  ['syn-n', /\b\d[\d_]*\b/],
  ['syn-f', /[A-Za-z_$][\w$]*(?=\()/],
  ['syn-t', /\b[A-Z][\w$]*\b/],
] as const

const TOKEN_PATTERN = new RegExp(TOKENS.map(([, pattern]) => `(${pattern.source})`).join('|'), 'g')

interface Piece {
  text: string
  className: string
}

function split(code: string): Piece[] {
  const pieces: Piece[] = []
  let end = 0
  for (const match of code.matchAll(TOKEN_PATTERN)) {
    if (match.index > end) pieces.push({ text: code.slice(end, match.index), className: 'syn-x' })
    const kind = match.slice(1).findIndex((group) => group !== undefined)
    pieces.push({ text: match[0], className: TOKENS[kind][0] })
    end = match.index + match[0].length
  }
  if (end < code.length) pieces.push({ text: code.slice(end), className: 'syn-x' })
  return pieces
}

export function Highlight({ code }: { code: string }) {
  if (!code) return ' '
  return split(code).map(({ text, className }, index) => (
    <span key={index} className={className}>
      {text}
    </span>
  ))
}
