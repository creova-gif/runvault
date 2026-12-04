import Link from "next/link";

const NAV = [
  { href: "/live", label: "Live egress" },
  { href: "/receipts", label: "Receipts" },
  { href: "/policy", label: "Policy" },
  { href: "/scopes", label: "Scopes" },
  { href: "/simulate", label: "Simulate" },
  { href: "/doctor", label: "Doctor" },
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
      {NAV.map((item) => (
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
      ))}
    </aside>
  );
}
