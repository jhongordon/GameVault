import type { DashboardMockData } from "./types";

export const dashboardMockData: DashboardMockData = {
  stats: [
    {
      label: "Games in library",
      value: "128",
      detail: "Across 5 platforms",
      icon: "gamepad",
      tone: "violet",
    },
    {
      label: "In the backlog",
      value: "42",
      detail: "Plenty of worlds ahead",
      icon: "bookmark",
      tone: "blue",
    },
    {
      label: "Currently playing",
      value: "03",
      detail: "Pick up where you left off",
      icon: "play",
      tone: "green",
    },
    {
      label: "Total playtime",
      value: "286h",
      detail: "And 42 minutes well spent",
      icon: "clock",
      tone: "amber",
    },
  ],
  recentlyPlayed: [
    {
      id: "bg3",
      title: "Baldur’s Gate 3",
      platform: "PC · RPG",
      lastPlayed: "Today, 8:42 PM",
      sessionLength: "2h 18m",
      coverTone: "violet",
      coverMark: "BG",
    },
    {
      id: "hollow-knight",
      title: "Hollow Knight",
      platform: "Nintendo Switch · Metroidvania",
      lastPlayed: "Yesterday",
      sessionLength: "1h 06m",
      coverTone: "blue",
      coverMark: "HK",
    },
    {
      id: "elden-ring",
      title: "Elden Ring",
      platform: "PlayStation 5 · Action RPG",
      lastPlayed: "Dec 20",
      sessionLength: "3h 22m",
      coverTone: "ember",
      coverMark: "ER",
    },
    {
      id: "stardew-valley",
      title: "Stardew Valley",
      platform: "PC · Simulation",
      lastPlayed: "Dec 19",
      sessionLength: "47m",
      coverTone: "green",
      coverMark: "SV",
    },
  ],
};
