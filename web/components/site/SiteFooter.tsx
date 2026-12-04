import Link from "next/link";

export function SiteFooter() {
  return (
    <footer
      style={{
        borderTop: "1px solid var(--color-border)",
        marginTop: "var(--spacing-24)",
        padding: "var(--spacing-10) var(--spacing-6)",
      }}
    >
      <div
        style={{
          maxWidth: "var(--container-app)",
          margin: "0 auto",
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          flexWrap: "wrap",
          gap: "var(--spacing-6)",
          fontSize: "var(--text-sm)",
          color: "var(--color-text-faint)",
        }}
      >
        <span className="mono" style={{ fontFamily: "var(--font-brand)" }}>
          runvault — zero-secret egress for AI agents
        </span>
        <nav style={{ display: "flex", gap: "var(--spacing-5)" }} aria-label="Footer">
          <Link href="/docs">Docs</Link>
          <Link href="/cli">CLI</Link>
          <Link href="/security">Security</Link>
          <Link href="/pricing">Pricing</Link>
          <Link href="/changelog">Changelog</Link>
          <a href="https://github.com/creova-gif/runvault">GitHub</a>
        </nav>
      </div>
    </footer>
  );
}
