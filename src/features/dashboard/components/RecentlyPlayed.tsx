import { Icon } from "../../../shared/components/Icon";
import type { RecentGame } from "../types";

type RecentlyPlayedProps = {
  games: RecentGame[];
};

export function RecentlyPlayed({ games }: RecentlyPlayedProps) {
  return (
    <section className="panel recent-panel" aria-labelledby="recent-heading">
      <div className="panel-heading">
        <div>
          <p className="section-kicker">YOUR PLAY HISTORY</p>
          <h2 id="recent-heading">Recently played</h2>
        </div>
        <span className="recent-count">Last {games.length} sessions</span>
      </div>

      {games.length > 0 ? (
        <ul className="recent-list">
          {games.map((game) => (
            <li className="recent-row" key={game.id}>
              <div className={`cover-placeholder cover-placeholder--${game.coverTone}`} aria-hidden="true">
                <span className="cover-mark">{game.coverMark}</span>
                <span className="cover-sheen" />
              </div>
              <div className="recent-game-copy">
                <h3>{game.title}</h3>
                <p>{game.platform}</p>
              </div>
              <div className="recent-session">
                <span>{game.lastPlayed}</span>
                <strong>{game.sessionLength}</strong>
              </div>
              <span className="recent-arrow" aria-hidden="true">
                <Icon name="arrow-up-right" size={17} />
              </span>
            </li>
          ))}
        </ul>
      ) : (
        <div className="empty-state">
          <span className="empty-state-icon" aria-hidden="true">
            <Icon name="gamepad" size={24} />
          </span>
          <h3>Your next session starts here</h3>
          <p>Games you play will show up in this space.</p>
        </div>
      )}
    </section>
  );
}
