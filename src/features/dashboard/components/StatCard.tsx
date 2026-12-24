import { Icon } from "../../../shared/components/Icon";
import type { DashboardStat } from "../types";

type StatCardProps = {
  stat: DashboardStat;
};

export function StatCard({ stat }: StatCardProps) {
  return (
    <article className={`stat-card stat-card--${stat.tone}`}>
      <div className="stat-card-topline">
        <span className="stat-label">{stat.label}</span>
        <span className="stat-icon" aria-hidden="true">
          <Icon name={stat.icon} size={19} />
        </span>
      </div>
      <p className="stat-value">{stat.value}</p>
      <p className="stat-detail">{stat.detail}</p>
    </article>
  );
}
