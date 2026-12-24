import { Icon } from "../shared/components/Icon";

const navigationItems = [
  { label: "Overview", icon: "dashboard", current: true },
  { label: "Library", icon: "library" },
  { label: "Backlog", icon: "bookmark" },
  { label: "Collections", icon: "collections" },
  { label: "Statistics", icon: "chart" },
  { label: "Discover", icon: "sparkles" },
] as const;

export function Sidebar() {
  return (
    <aside className="sidebar" aria-label="GameVault sidebar">
      <a className="brand" href="#main-content" aria-label="GameVault home">
        <span className="brand-mark" aria-hidden="true">
          <Icon name="vault" size={21} />
        </span>
        <span className="brand-name">Game<span>Vault</span></span>
      </a>

      <div className="sidebar-label">WORKSPACE</div>
      <nav className="sidebar-nav" aria-label="Primary navigation">
        {navigationItems.map((item) =>
          "current" in item && item.current ? (
            <span
              className="nav-item nav-item--current"
              aria-current="page"
              aria-label="Overview, current page"
              key={item.label}
              title={item.label}
            >
              <Icon name={item.icon} size={19} />
              <span className="nav-label">{item.label}</span>
            </span>
          ) : (
            <button
              className="nav-item nav-item--placeholder"
              aria-label={`${item.label}, coming in a later issue`}
              disabled
              key={item.label}
              title={`${item.label} navigation is coming in a later issue`}
              type="button"
            >
              <Icon name={item.icon} size={19} />
              <span className="nav-label">{item.label}</span>
              <span className="nav-soon">SOON</span>
            </button>
          ),
        )}
      </nav>

      <div className="sidebar-bottom">
        <button
          className="nav-item nav-item--placeholder"
          aria-label="Settings, coming in a later issue"
          disabled
          title="Settings are coming in a later issue"
          type="button"
        >
          <Icon name="settings" size={19} />
          <span className="nav-label">Settings</span>
          <span className="nav-soon">SOON</span>
        </button>
        <div className="local-profile" aria-label="Single-player local profile">
          <span className="profile-avatar" aria-hidden="true">G</span>
          <span className="profile-copy">
            <span className="profile-name">Local player</span>
            <span className="profile-status">SINGLE-PLAYER</span>
          </span>
          <span className="profile-indicator" aria-hidden="true" />
        </div>
      </div>
    </aside>
  );
}
