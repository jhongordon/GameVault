import { AppShell } from "./app/AppShell";
import { DashboardPage } from "./features/dashboard/DashboardPage";
import "./styles/global.css";

function App() {
  return (
    <AppShell>
      <DashboardPage />
    </AppShell>
  );
}

export default App;
