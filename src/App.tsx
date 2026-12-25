import { AppShell } from "./app/AppShell";
import { PlaceholderPage } from "./app/PlaceholderPage";
import { routePaths } from "./app/navigation/routes";
import { DashboardPage } from "./features/dashboard/DashboardPage";
import { Route, Routes } from "react-router";
import "./styles/global.css";

function App() {
  return (
    <Routes>
      <Route element={<AppShell />}>
        <Route index element={<DashboardPage />} />
        <Route path={routePaths.library.slice(1)} element={<PlaceholderPage title="Library" />} />
        <Route path={routePaths.backlog.slice(1)} element={<PlaceholderPage title="Backlog" />} />
        <Route path={routePaths.collections.slice(1)} element={<PlaceholderPage title="Collections" />} />
        <Route path={routePaths.statistics.slice(1)} element={<PlaceholderPage title="Statistics" />} />
        <Route path={routePaths.discover.slice(1)} element={<PlaceholderPage title="Discover" />} />
        <Route path={routePaths.settings.slice(1)} element={<PlaceholderPage title="Settings" />} />
        <Route path="*" element={<PlaceholderPage title="Page not found" isNotFound />} />
      </Route>
    </Routes>
  );
}

export default App;
