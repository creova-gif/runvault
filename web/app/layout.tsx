import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "RunVault Console",
  description: "Zero-secret egress credential broker — live audit console",
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
