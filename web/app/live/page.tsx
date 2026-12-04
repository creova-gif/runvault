import { AppShell } from "@/components/AppShell";
import { LiveFeed } from "@/components/LiveFeed";

export default function LivePage() {
  return (
    <AppShell title="Live egress" meta="tape: ~/.runvault/tape.jsonl">
      <LiveFeed />
    </AppShell>
  );
}
