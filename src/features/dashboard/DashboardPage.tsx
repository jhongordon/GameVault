import { RecentlyPlayed } from "./components/RecentlyPlayed";
import { QuickActions } from "./components/QuickActions";
import { StatCard } from "./components/StatCard";
import { dashboardMockData } from "./mockData";

export function DashboardPage() {
  return (
    <div className="dashboard-page">
      <header className="dashboard-header">
        <div>
          <p className="page-eyebrow">YOUR PERSONAL GAME LIBRARY</p>
          <h1 data-route-heading tabIndex={-1}>Welcome back, player.</h1>
          <p className="page-subtitle">A little progress, a lot of worlds left to explore.</p>
        </div>
        <div className="header-status" aria-label="Static dashboard preview using mock data">
          <span className="header-status-dot" aria-hidden="true" />
          <span>MOCK DATA</span>
        </div>
      </header>

      <section className="stats-grid" aria-label="Library overview">
        {dashboardMockData.stats.map((stat) => (
          <StatCard key={stat.label} stat={stat} />
        ))}
      </section>

      <div className="dashboard-lower-grid">
        <RecentlyPlayed games={dashboardMockData.recentlyPlayed} />
        <QuickActions />
      </div>
    </div>
  );
}
