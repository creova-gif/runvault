import Link from "next/link";

const LINKS = [
  { href: "/how-it-works", label: "How it works" },
  { href: "/security", label: "Security" },
  { href: "/docs", label: "Docs" },
  { href: "/cli", label: "CLI" },
  { href: "/pricing", label: "Pricing" },
  { href: "/changelog", label: "Changelog" },
];

export function SiteNav() {
  return (
    <header
      style={{
        borderBottom: "1px solid var(--color-border)",
        background: "var(--color-bg)",
        position: "sticky",
        top: 0,
        zIndex: 10,
      }}
    >
      <div
        style={{
          maxWidth: "var(--container-app)",
          margin: "0 auto",
          padding: "var(--spacing-4) var(--spacing-6)",
          display: "flex",
          alignItems: "center",
          gap: "var(--spacing-8)",
        }}
      >
        <Link
          href="/"
          className="mono"
          style={{
            fontFamily: "var(--font-brand)",
            fontWeight: 700,
            fontSize: "var(--text-lg)",
            color: "var(--color-text)",
            letterSpacing: "var(--tracking-tight)",
          }}
        >
          runvault
        </Link>
        <nav style={{ display: "flex", gap: "var(--spacing-5)", flex: 1 }} aria-label="Site">
          {LINKS.map((l) => (
            <Link
              key={l.href}
              href={l.href}
              style={{ fontSize: "var(--text-sm)", color: "var(--color-text-muted)" }}
            >
              {l.label}
            </Link>
          ))}
        </nav>
        <Link
          href="/live"
          style={{
            fontSize: "var(--text-sm)",
            fontWeight: 600,
            color: "var(--color-text)",
            border: "1px solid var(--color-border-strong)",
            borderRadius: "var(--radius-md)",
            padding: "var(--spacing-2) var(--spacing-4)",
          }}
        >
          Console →
        </Link>
      </div>
    </header>
  );
}
