// Terminal specimen block — phosphor terminal on light pages.
export function Terminal({ children }: { children: string }) {
  return (
    <pre
      className="mono"
      tabIndex={0}
      aria-label="Terminal command"
      style={{
        background: "var(--color-ink-950)",
        color: "var(--color-ink-100)",
        borderRadius: "var(--radius-lg)",
        padding: "var(--spacing-5)",
        fontSize: "var(--text-sm)",
        lineHeight: "var(--leading-relaxed)",
        overflowX: "auto",
        margin: 0,
      }}
    >
      <code>{children}</code>
    </pre>
  );
}
