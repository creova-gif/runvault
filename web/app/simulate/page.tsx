import { AppShell } from "@/components/AppShell";
import { SimulateForm } from "@/components/SimulateForm";

export default function SimulatePage() {
  return (
    <AppShell title="Simulate" meta="dry-run policy evaluation — no request sent">
      <SimulateForm />
    </AppShell>
  );
}
