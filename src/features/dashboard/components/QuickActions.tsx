import { Icon } from "../../../shared/components/Icon";

const actions = [
  {
    label: "Add a game",
    detail: "Grow your collection",
    icon: "plus",
  },
  {
    label: "Log a session",
    detail: "Keep your playtime current",
    icon: "clock",
  },
] as const;

export function QuickActions() {
  return (
    <section className="panel actions-panel" aria-labelledby="actions-heading">
      <div className="panel-heading">
        <div>
          <p className="section-kicker">MAKE IT YOURS</p>
          <h2 id="actions-heading">Quick actions</h2>
        </div>
      </div>
      <div className="quick-actions-list">
        {actions.map((action) => (
          <button className="quick-action" disabled key={action.label} type="button">
            <span className="quick-action-icon" aria-hidden="true">
              <Icon name={action.icon} size={18} />
            </span>
            <span className="quick-action-copy">
              <strong>{action.label}</strong>
              <span>{action.detail}</span>
            </span>
            <span className="coming-soon">SOON</span>
          </button>
        ))}
      </div>
      <div className="actions-note">
        <span className="note-dot" aria-hidden="true" />
        <p>Library tools are on the way.</p>
      </div>
    </section>
  );
}
