/** Friendly empty-state artwork: the app icon in front of two floating media cards. */
export function EmptyIllustration({ className }: { className?: string }) {
  return (
    <svg className={className} width="236" height="150" viewBox="0 0 236 150" fill="none" aria-hidden>
      <defs>
        <linearGradient id="ei-icon" x1="0.2" y1="0" x2="0.8" y2="1">
          <stop offset="0" stopColor="#5AC8FF" />
          <stop offset="0.5" stopColor="#1F7BFF" />
          <stop offset="1" stopColor="#4A3AE0" />
        </linearGradient>
        <linearGradient id="ei-a" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#FFB199" />
          <stop offset="1" stopColor="#FF7A9A" />
        </linearGradient>
        <linearGradient id="ei-b" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#A78BFA" />
          <stop offset="1" stopColor="#6366F1" />
        </linearGradient>
        <filter id="ei-shadow" x="-30%" y="-30%" width="160%" height="170%">
          <feDropShadow dx="0" dy="6" stdDeviation="8" floodColor="#0B1E5C" floodOpacity="0.22" />
        </filter>
        <filter id="ei-soft" x="-30%" y="-30%" width="160%" height="170%">
          <feDropShadow dx="0" dy="4" stdDeviation="6" floodColor="#000" floodOpacity="0.12" />
        </filter>
      </defs>

      {/* left card: video */}
      <g transform="rotate(-9 52 78)" filter="url(#ei-soft)">
        <rect x="8" y="46" width="92" height="64" rx="11" fill="var(--surface)" />
        <rect x="14" y="52" width="80" height="45" rx="7" fill="url(#ei-a)" />
        <path d="M49 67.5v14l11.5-7z" fill="#fff" opacity="0.95" />
        <rect x="14" y="101" width="44" height="4" rx="2" fill="var(--text-quaternary)" />
      </g>

      {/* right card: audio */}
      <g transform="rotate(9 184 78)" filter="url(#ei-soft)">
        <rect x="136" y="46" width="92" height="64" rx="11" fill="var(--surface)" />
        <rect x="142" y="52" width="80" height="45" rx="7" fill="url(#ei-b)" />
        {[0, 1, 2, 3, 4, 5, 6].map((i) => (
          <rect key={i} x={160 + i * 7} y={74.5 - [6, 11, 15, 9, 13, 7, 4][i]! / 2} width="3.5" height={[6, 11, 15, 9, 13, 7, 4][i]} rx="1.75" fill="#fff" opacity="0.92" />
        ))}
        <rect x="142" y="101" width="38" height="4" rx="2" fill="var(--text-quaternary)" />
      </g>

      {/* app icon */}
      <g filter="url(#ei-shadow)">
        <rect x="76" y="22" width="84" height="84" rx="20" fill="url(#ei-icon)" />
      </g>
      <rect x="76.5" y="22.5" width="83" height="83" rx="19.5" stroke="#fff" strokeOpacity="0.25" />
      <g stroke="#fff" strokeWidth="8" strokeLinecap="round" strokeLinejoin="round">
        <path d="M118 40v30" />
        <path d="M105.5 58.5L118 71l12.5-12.5" />
        <path d="M100 87h36" strokeWidth="7" />
      </g>

      {/* sparkles */}
      <path d="M182 18l2.2 5.3 5.3 2.2-5.3 2.2-2.2 5.3-2.2-5.3-5.3-2.2 5.3-2.2z" fill="var(--accent)" opacity="0.6" />
      <path d="M44 22l1.5 3.5 3.5 1.5-3.5 1.5-1.5 3.5-1.5-3.5-3.5-1.5 3.5-1.5z" fill="#FF9F0A" opacity="0.7" />
      <circle cx="200" cy="128" r="3" fill="var(--accent)" opacity="0.3" />
      <circle cx="30" cy="128" r="2.5" fill="#FF375F" opacity="0.35" />
    </svg>
  );
}
