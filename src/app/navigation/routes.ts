import type { IconName } from "../../shared/components/Icon";

export const routePaths = {
  overview: "/",
  library: "/library",
  backlog: "/backlog",
  collections: "/collections",
  statistics: "/statistics",
  discover: "/discover",
  settings: "/settings",
} as const;

export type NavigationItem = {
  label: string;
  to: (typeof routePaths)[keyof typeof routePaths];
  icon: IconName;
  preview?: true;
};

export const primaryNavigationItems: readonly NavigationItem[] = [
  { label: "Overview", to: routePaths.overview, icon: "dashboard" },
  { label: "Library", to: routePaths.library, icon: "library", preview: true },
  { label: "Backlog", to: routePaths.backlog, icon: "bookmark", preview: true },
  { label: "Collections", to: routePaths.collections, icon: "collections", preview: true },
  { label: "Statistics", to: routePaths.statistics, icon: "chart", preview: true },
  { label: "Discover", to: routePaths.discover, icon: "sparkles", preview: true },
];

export const settingsNavigationItem: NavigationItem = {
  label: "Settings",
  to: routePaths.settings,
  icon: "settings",
  preview: true,
};
