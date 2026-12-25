import { Icon } from "../shared/components/Icon";
import { Link, NavLink } from "react-router";
import { primaryNavigationItems, routePaths, settingsNavigationItem } from "./navigation/routes";

export function Sidebar() {
  return (
    <aside className="sidebar" aria-label="GameVault sidebar">
      <Link className="brand" to={routePaths.overview} aria-label="GameVault overview">
        <span className="brand-mark" aria-hidden="true">
          <Icon name="vault" size={21} />
        </span>
        <span className="brand-name">Game<span>Vault</span></span>
      </Link>

      <div className="sidebar-label">WORKSPACE</div>
      <nav className="sidebar-nav" aria-label="Primary navigation">
        {primaryNavigationItems.map((item) => (
          <NavLink
            aria-label={item.preview ? `${item.label}, preview page` : item.label}
            className={({ isActive }) => `nav-item${isActive ? " nav-item--current" : ""}`}
            end
            key={item.to}
            title={item.preview ? `${item.label} preview` : item.label}
            to={item.to}
          >
            <Icon name={item.icon} size={19} />
            <span className="nav-label">{item.label}</span>
            {item.preview && <span className="nav-soon" aria-hidden="true">SOON</span>}
          </NavLink>
        ))}
      </nav>

      <div className="sidebar-bottom">
        <nav aria-label="Settings navigation">
          <NavLink
            aria-label="Settings, preview page"
            className={({ isActive }) => `nav-item${isActive ? " nav-item--current" : ""}`}
            end
            title="Settings preview"
            to={settingsNavigationItem.to}
          >
            <Icon name={settingsNavigationItem.icon} size={19} />
            <span className="nav-label">Settings</span>
            <span className="nav-soon" aria-hidden="true">SOON</span>
          </NavLink>
        </nav>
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
