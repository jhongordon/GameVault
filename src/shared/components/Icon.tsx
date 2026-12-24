import type { ReactNode, SVGProps } from "react";

export type IconName =
  | "vault"
  | "dashboard"
  | "library"
  | "bookmark"
  | "collections"
  | "chart"
  | "sparkles"
  | "settings"
  | "gamepad"
  | "clock"
  | "arrow-up-right"
  | "plus"
  | "play";

type IconProps = SVGProps<SVGSVGElement> & {
  name: IconName;
  size?: number;
};

const paths: Record<IconName, ReactNode> = {
  vault: (
    <>
      <path d="M4.5 6.5h15v12h-15z" />
      <path d="M7.5 6.5V4.75h9V6.5M9 18.5v1.75m6-1.75v1.75" />
      <circle cx="12" cy="12.5" r="3.1" />
      <path d="M12 9.4v6.2m-3.1-3.1h6.2" />
    </>
  ),
  dashboard: (
    <>
      <rect x="3.5" y="3.5" width="7" height="7" rx="1.5" />
      <rect x="13.5" y="3.5" width="7" height="7" rx="1.5" />
      <rect x="3.5" y="13.5" width="7" height="7" rx="1.5" />
      <rect x="13.5" y="13.5" width="7" height="7" rx="1.5" />
    </>
  ),
  library: (
    <>
      <path d="M5 4.5h11.5a2 2 0 0 1 2 2v13H7a2 2 0 0 1-2-2z" />
      <path d="M5 4.5v13a2 2 0 0 0 2 2m2-11h6m-6 4h6" />
      <path d="M18.5 17.5h1.75" />
    </>
  ),
  bookmark: <path d="M6 4.5h12v16l-6-3.8-6 3.8z" />,
  collections: (
    <>
      <path d="m12 3.5 8.5 4.75-8.5 4.8-8.5-4.8z" />
      <path d="m3.5 12.5 8.5 4.8 8.5-4.8M3.5 16.5l8.5 4.8 8.5-4.8" />
    </>
  ),
  chart: (
    <>
      <path d="M4 19.5h16" />
      <rect x="5" y="11" width="3.5" height="6.5" rx="1" />
      <rect x="10.25" y="7.5" width="3.5" height="10" rx="1" />
      <rect x="15.5" y="4.5" width="3.5" height="13" rx="1" />
    </>
  ),
  sparkles: (
    <>
      <path d="m12 3 1.7 5.3L19 10l-5.3 1.7L12 17l-1.7-5.3L5 10l5.3-1.7z" />
      <path d="m19 15 .8 2.2L22 18l-2.2.8L19 21l-.8-2.2L16 18l2.2-.8z" />
    </>
  ),
  settings: (
    <>
      <circle cx="12" cy="12" r="3" />
      <path d="m19.4 13.5 1.1.9-1.5 2.6-1.4-.5a7.5 7.5 0 0 1-1.7 1l-.3 1.5h-3l-.4-1.5a7.5 7.5 0 0 1-1.7-1l-1.4.5-1.5-2.6 1.1-.9a7 7 0 0 1 0-2l-1.1-.9 1.5-2.6 1.4.5a7.5 7.5 0 0 1 1.7-1l.4-1.5h3l.3 1.5a7.5 7.5 0 0 1 1.7 1l1.4-.5 1.5 2.6-1.1.9a7 7 0 0 1 0 2z" />
    </>
  ),
  gamepad: (
    <>
      <path d="M7 8.5h10a4 4 0 0 1 3.9 4.9l-.8 3.3a2.2 2.2 0 0 1-3.6 1.2l-2.1-1.8h-4.8l-2.1 1.8a2.2 2.2 0 0 1-3.6-1.2l-.8-3.3A4 4 0 0 1 7 8.5z" />
      <path d="M7.5 11.5v4m-2-2h4m7-1h.01m2 2h.01" />
    </>
  ),
  clock: (
    <>
      <circle cx="12" cy="12" r="8.5" />
      <path d="M12 7v5l3.5 2" />
    </>
  ),
  "arrow-up-right": <path d="M7 17 17 7M8 7h9v9" />,
  plus: <path d="M12 5v14m-7-7h14" />,
  play: <path d="m9 6.5 9 5.5-9 5.5z" />,
};

export function Icon({ name, size = 20, ...props }: IconProps) {
  return (
    <svg
      aria-hidden="true"
      fill="none"
      height={size}
      stroke="currentColor"
      strokeLinecap="round"
      strokeLinejoin="round"
      strokeWidth="1.7"
      viewBox="0 0 24 24"
      width={size}
      {...props}
    >
      {paths[name]}
    </svg>
  );
}
