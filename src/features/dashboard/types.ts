export type DashboardStat = {
  label: string;
  value: string;
  detail: string;
  icon: "gamepad" | "bookmark" | "play" | "clock";
  tone: "violet" | "blue" | "green" | "amber";
};

export type RecentGame = {
  id: string;
  title: string;
  platform: string;
  lastPlayed: string;
  sessionLength: string;
  coverTone: "violet" | "blue" | "green" | "ember";
  coverMark: string;
};

export type DashboardMockData = {
  stats: DashboardStat[];
  recentlyPlayed: RecentGame[];
};
