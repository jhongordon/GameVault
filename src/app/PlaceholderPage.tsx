import { Icon } from "../shared/components/Icon";

type PlaceholderPageProps = {
  title: string;
  isNotFound?: boolean;
};

export function PlaceholderPage({ title, isNotFound = false }: PlaceholderPageProps) {
  const description = isNotFound
    ? "That address does not match a GameVault page. Choose a section from the sidebar."
    : "This section is planned for a later issue. Its navigation is ready, but the feature is not implemented yet.";

  return (
    <div className="dashboard-page placeholder-page">
      <section className="panel placeholder-panel" aria-labelledby="placeholder-heading">
        <span className="empty-state-icon" aria-hidden="true">
          <Icon name={isNotFound ? "gamepad" : "sparkles"} size={23} />
        </span>
        <p className="section-kicker">{isNotFound ? "PAGE NOT FOUND" : "FEATURE PREVIEW"}</p>
        <h1 id="placeholder-heading" data-route-heading tabIndex={-1}>{title}</h1>
        <p className="placeholder-description">{description}</p>
      </section>
    </div>
  );
}
