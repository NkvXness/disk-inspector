import { DashboardPage } from "./DashboardPage";
import { Sidebar } from "./Sidebar";

export function AppShell() {
  return (
    <div className="app-shell">
      <Sidebar />
      <DashboardPage />
    </div>
  );
}
