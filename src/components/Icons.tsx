import type { ReactNode, SVGProps } from 'react';

type IconProps = SVGProps<SVGSVGElement> & { size?: number };

function Svg({ size = 20, children, ...rest }: IconProps & { children: ReactNode }) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 24 24"
      width={size}
      height={size}
      aria-hidden="true"
      focusable="false"
      {...rest}
    >
      {children}
    </svg>
  );
}

/* Stroke icons for UI controls. */
const stroke = {
  fill: 'none',
  stroke: 'currentColor',
  strokeWidth: 2,
  strokeLinecap: 'round' as const,
  strokeLinejoin: 'round' as const,
};

export const SunIcon = (p: IconProps) => (
  <Svg {...p} {...stroke}>
    <circle cx="12" cy="12" r="4" />
    <path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M4.93 19.07l1.41-1.41M17.66 6.34l1.41-1.41" />
  </Svg>
);

export const MoonIcon = (p: IconProps) => (
  <Svg {...p} {...stroke}>
    <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" />
  </Svg>
);

export const SearchIcon = (p: IconProps) => (
  <Svg {...p} {...stroke}>
    <circle cx="11" cy="11" r="7" />
    <path d="m20 20-3.5-3.5" />
  </Svg>
);

export const MenuIcon = (p: IconProps) => (
  <Svg {...p} {...stroke}>
    <path d="M4 6h16M4 12h16M4 18h16" />
  </Svg>
);

export const CloseIcon = (p: IconProps) => (
  <Svg {...p} {...stroke}>
    <path d="M18 6 6 18M6 6l12 12" />
  </Svg>
);

export const ChevronLeftIcon = (p: IconProps) => (
  <Svg {...p} {...stroke}>
    <path d="m15 18-6-6 6-6" />
  </Svg>
);

export const ChevronRightIcon = (p: IconProps) => (
  <Svg {...p} {...stroke}>
    <path d="m9 18 6-6-6-6" />
  </Svg>
);

export const ExpandIcon = (p: IconProps) => (
  <Svg {...p} {...stroke}>
    <path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7" />
  </Svg>
);

export const ArrowUpIcon = (p: IconProps) => (
  <Svg {...p} {...stroke}>
    <path d="M12 19V5M5 12l7-7 7 7" />
  </Svg>
);

export const QuoteIcon = (p: IconProps) => (
  <Svg {...p} {...stroke}>
    <path d="M7 7h4v4H8v1a3 3 0 0 0 3 3M14 7h4v4h-3v1a3 3 0 0 0 3 3" />
  </Svg>
);

export const CopyIcon = (p: IconProps) => (
  <Svg {...p} {...stroke}>
    <rect x="9" y="9" width="11" height="11" rx="2" />
    <path d="M5 15V5a2 2 0 0 1 2-2h8" />
  </Svg>
);

export const CheckIcon = (p: IconProps) => (
  <Svg {...p} {...stroke}>
    <path d="m5 12 5 5L20 7" />
  </Svg>
);

export const ExternalIcon = (p: IconProps) => (
  <Svg {...p} {...stroke}>
    <path d="M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5" />
  </Svg>
);

export const DownloadIcon = (p: IconProps) => (
  <Svg {...p} {...stroke}>
    <path d="M12 4v12M6 11l6 6 6-6M4 20h16" />
  </Svg>
);

export const PrintIcon = (p: IconProps) => (
  <Svg {...p} {...stroke}>
    <path d="M6 9V3h12v6M6 18H4a1 1 0 0 1-1-1v-6a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v6a1 1 0 0 1-1 1h-2" />
    <rect x="6" y="14" width="12" height="7" />
  </Svg>
);

/* Brand / academic profile icons (filled). */
const brand: Record<string, (p: IconProps) => ReactNode> = {
  github: (p) => (
    <Svg {...p} fill="currentColor">
      <path d="M12 .5C5.65.5.5 5.65.5 12c0 5.1 3.29 9.42 7.86 10.95.57.1.78-.25.78-.55v-2.03c-3.19.69-3.87-1.54-3.87-1.54-.52-1.33-1.28-1.68-1.28-1.68-1.05-.71.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.76 2.7 1.25 3.36.96.1-.75.4-1.25.73-1.54-2.55-.29-5.23-1.27-5.23-5.66 0-1.25.45-2.27 1.18-3.07-.12-.29-.51-1.46.11-3.04 0 0 .96-.31 3.15 1.18a10.97 10.97 0 0 1 5.74 0c2.19-1.49 3.14-1.18 3.14-1.18.63 1.58.23 2.75.11 3.04.74.8 1.18 1.82 1.18 3.07 0 4.4-2.69 5.37-5.25 5.65.41.36.78 1.06.78 2.13v3.16c0 .3.2.66.79.55A11.52 11.52 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5z" />
    </Svg>
  ),
  linkedin: (p) => (
    <Svg {...p} fill="currentColor">
      <path d="M20.45 20.45h-3.56v-5.57c0-1.33-.03-3.04-1.85-3.04-1.85 0-2.13 1.44-2.13 2.94v5.67H9.35V9h3.41v1.56h.05c.48-.9 1.64-1.85 3.37-1.85 3.6 0 4.27 2.37 4.27 5.45v6.29zM5.34 7.43a2.07 2.07 0 1 1 0-4.14 2.07 2.07 0 0 1 0 4.14zM3.56 20.45h3.56V9H3.56v11.45zM22.23 0H1.77C.79 0 0 .77 0 1.72v20.56C0 23.23.79 24 1.77 24h20.46c.98 0 1.77-.77 1.77-1.72V1.72C24 .77 23.21 0 22.23 0z" />
    </Svg>
  ),
  twitter: (p) => (
    <Svg {...p} fill="currentColor">
      <path d="M18.244 2.25h3.308l-7.227 8.26 8.502 11.24H16.17l-4.714-6.231-5.401 6.231H2.747l7.73-8.835L1.254 2.25H8.08l4.253 5.622zm-1.161 17.52h1.833L7.084 4.126H5.117z" />
    </Svg>
  ),
  scholar: (p) => (
    <Svg {...p} fill="currentColor">
      <path d="M12 3 1 9l4 2.18V17c0 1.1 3.13 3 7 3s7-1.9 7-3v-5.82L23 9zm0 2.18L19.39 9 12 12.82 4.61 9zm5 10.32c0 .5-2.24 2-5 2s-5-1.5-5-2v-4.39l5 2.73 5-2.73z" />
    </Svg>
  ),
  orcid: (p) => (
    <Svg {...p}>
      <circle cx="12" cy="12" r="11" fill="currentColor" />
      <text x="12" y="16" textAnchor="middle" fontSize="10" fontWeight="700" fontFamily="system-ui, sans-serif" fill="var(--surface, #fff)">
        iD
      </text>
    </Svg>
  ),
  researchgate: (p) => (
    <Svg {...p}>
      <rect x="1" y="1" width="22" height="22" rx="4" fill="currentColor" />
      <text x="12" y="16" textAnchor="middle" fontSize="9.5" fontWeight="700" fontFamily="system-ui, sans-serif" fill="var(--surface, #fff)">
        RG
      </text>
    </Svg>
  ),
  semanticscholar: (p) => (
    <Svg {...p}>
      <rect x="1" y="1" width="22" height="22" rx="4" fill="currentColor" />
      <text x="12" y="16" textAnchor="middle" fontSize="9.5" fontWeight="700" fontFamily="system-ui, sans-serif" fill="var(--surface, #fff)">
        S2
      </text>
    </Svg>
  ),
  email: (p) => (
    <Svg {...p} {...stroke}>
      <rect x="3" y="5" width="18" height="14" rx="2" />
      <path d="m3 7 9 6 9-6" />
    </Svg>
  ),
  website: (p) => (
    <Svg {...p} {...stroke}>
      <circle cx="12" cy="12" r="9" />
      <path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" />
    </Svg>
  ),
};

/** Icon for a social / academic profile key from about.json. */
export function SocialIcon({ name, ...props }: IconProps & { name: string }) {
  const render = brand[name] ?? brand.website;
  return <>{render(props)}</>;
}
