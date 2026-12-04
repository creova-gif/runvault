import Link from "next/link";

const NAV = [
  { href: "/live", label: "Live egress" },
  { href: "/receipts", label: "Receipts", planned: true },
  { href: "/policy", label: "Policy", planned: true },
  { href: "/scopes", label: "Scopes", planned: true },
  { href: "/simulate", label: "Simulate", planned: true },
  { href: "/doctor", label: "Doctor", planned: true },
];

export function Sidebar() {
  return (
    <aside
      style={{
        width: 220,
        flexShrink: 0,
        borderRight: "1px solid var(--color-border)",
        background: "var(--color-surface)",
        padding: "var(--spacing-4) var(--spacing-3)",
        display: "flex",
        flexDirection: "column",
        gap: "var(--spacing-1)",
        height: "100vh",
        position: "sticky",
        top: 0,
      }}
    >
      <div
        className="mono"
        style={{
          fontFamily: "var(--font-brand)",
          fontWeight: 700,
          fontSize: "var(--text-lg)",
          color: "var(--color-accent)",
          padding: "var(--spacing-2) var(--spacing-3)",
          letterSpacing: "var(--tracking-tight)",
        }}
      >
        runvault
      </div>
      <div
        style={{
          fontSize: "var(--text-xs)",
          color: "var(--color-text-faint)",
          textTransform: "uppercase",
          letterSpacing: "var(--tracking-wide)",
          padding: "0 var(--spacing-3) var(--spacing-2)",
        }}
      >
        Console
      </div>
      {NAV.map((item) =>
        item.planned ? (
          <div
            key={item.href}
            aria-disabled="true"
            title="Planned — not yet shipped"
            style={{
              display: "flex",
              justifyContent: "space-between",
              alignItems: "center",
              padding: "var(--spacing-2) var(--spacing-3)",
              borderRadius: "var(--radius-md)",
              fontSize: "var(--text-sm)",
              color: "var(--color-text-faint)",
              cursor: "not-allowed",
            }}
          >
            {item.label}
            <span
              style={{
                fontSize: "var(--text-xs)",
                border: "1px solid var(--color-border)",
                borderRadius: "var(--radius-full)",
                padding: "0 var(--spacing-2)",
              }}
            >
              planned
            </span>
          </div>
        ) : (
          <Link
            key={item.href}
            href={item.href}
            style={{
              padding: "var(--spacing-2) var(--spacing-3)",
              borderRadius: "var(--radius-md)",
              fontSize: "var(--text-sm)",
              color: "var(--color-text-muted)",
            }}
          >
            {item.label}
          </Link>
        )
      )}
    </aside>
  );
}
