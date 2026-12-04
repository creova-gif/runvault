export function Topbar({ title, meta }: { title: string; meta?: string }) {
  return (
    <header
      style={{
        height: 56,
        borderBottom: "1px solid var(--color-border)",
        display: "flex",
        alignItems: "center",
        justifyContent: "space-between",
        padding: "0 var(--spacing-6)",
        background: "var(--color-surface)",
      }}
    >
      <h1
        style={{
          margin: 0,
          fontSize: "var(--text-lg)",
          fontWeight: 600,
          letterSpacing: "var(--tracking-tight)",
        }}
      >
        {title}
      </h1>
      {meta ? (
        <span
          className="mono"
          style={{
            fontSize: "var(--text-xs)",
            color: "var(--color-text-faint)",
            fontVariantNumeric: "tabular-nums",
          }}
        >
          {meta}
        </span>
      ) : null}
    </header>
  );
}
