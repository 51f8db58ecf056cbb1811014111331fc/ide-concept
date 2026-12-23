export function Logo({ size = 26, className }: { size?: number; className?: string }) {
  return (
    <svg
      width={size}
      height={(size * 2) / 3}
      viewBox="0 0 24 16"
      fill="currentColor"
      fillRule="evenodd"
      className={className}
      aria-hidden="true"
    >
      <path d="M0 8a8 8 0 1 0 16 0a8 8 0 1 0 -16 0ZM8 8a8 8 0 1 0 16 0a8 8 0 1 0 -16 0Z" />
    </svg>
  )
}
