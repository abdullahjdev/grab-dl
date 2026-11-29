// Procedural 16:9 artwork used as thumbnails in the browser preview (no network needed).

const W = 640;
const H = 360;

function svg(body: string, defs = ""): string {
  const s = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" preserveAspectRatio="xMidYMid slice"><defs>${defs}</defs>${body}</svg>`;
  return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(s)}`;
}

function lg(id: string, stops: string[], vertical = true): string {
  const [x2, y2] = vertical ? ["0", "1"] : ["1", "0"];
  const st = stops.map((c, i) => `<stop offset="${i / (stops.length - 1)}" stop-color="${c}"/>`).join("");
  return `<linearGradient id="${id}" x1="0" y1="0" x2="${x2}" y2="${y2}">${st}</linearGradient>`;
}

function ridge(seed: number, base: number, amp: number, step = 40): string {
  let d = `M0 ${H} L0 ${base}`;
  for (let x = 0; x <= W + step; x += step) {
    const n = Math.sin(x * 0.013 * seed + seed) * 0.6 + Math.sin(x * 0.031 + seed * 3) * 0.4;
    const y = base - n * amp;
    d += ` L${x} ${y.toFixed(1)}`;
  }
  return `${d} L${W} ${H} Z`;
}

export const THUMBS = {
  fjord: svg(
    `<rect width="${W}" height="${H}" fill="url(#s)"/>
     <circle cx="470" cy="150" r="38" fill="#FFE3B3" opacity="0.9"/>
     <path d="${ridge(1.3, 190, 60)}" fill="#5B5F97" opacity="0.85"/>
     <path d="${ridge(2.1, 225, 50)}" fill="#3B3F72"/>
     <rect y="250" width="${W}" height="110" fill="url(#w)"/>
     <path d="M0 252 H${W}" stroke="#FFFFFF" stroke-opacity="0.25"/>`,
    lg("s", ["#FFB199", "#FF8E8E", "#8E7CC3"]) + lg("w", ["#3B3F72", "#1F2347"]),
  ),
  lofi: svg(
    `<rect width="${W}" height="${H}" fill="url(#s)"/>
     <circle cx="160" cy="110" r="46" fill="#FFF2D6"/>
     <circle cx="178" cy="98" r="40" fill="url(#s)" opacity="0.55"/>
     ${Array.from({ length: 12 }, (_, i) => {
       const x = i * 56 - 10;
       const h = 90 + ((i * 53) % 110);
       const windows = Array.from({ length: 6 }, (_, j) =>
         (i + j) % 3 === 0
           ? `<rect x="${x + 12 + (j % 2) * 18}" y="${H - h + 16 + Math.floor(j / 2) * 22}" width="8" height="10" rx="1.5" fill="#FFD27A" opacity="0.85"/>`
           : "",
       ).join("");
       return `<rect x="${x}" y="${H - h}" width="50" height="${h}" fill="#2A1E4A"/>${windows}`;
     }).join("")}`,
    lg("s", ["#2B2163", "#7A3B8F", "#F27A8A"]),
  ),
  code: svg(
    `<rect width="${W}" height="${H}" fill="#0F1426"/>
     <rect x="40" y="36" width="560" height="288" rx="14" fill="#151B33" stroke="#2A3358"/>
     <circle cx="64" cy="58" r="5" fill="#FF5F57"/><circle cx="82" cy="58" r="5" fill="#FEBC2E"/><circle cx="100" cy="58" r="5" fill="#28C840"/>
     ${Array.from({ length: 9 }, (_, i) => {
       const y = 92 + i * 24;
       const indent = [0, 1, 2, 2, 1, 2, 3, 1, 0][i]! * 26;
       const a = 60 + ((i * 47) % 140);
       const b = 40 + ((i * 31) % 120);
       const colors = ["#FF7AB2", "#7AD7FF", "#B7F27A", "#FFC66D"];
       return `<rect x="${70 + indent}" y="${y}" width="${a}" height="10" rx="5" fill="${colors[i % 4]}" opacity="0.9"/>
               <rect x="${80 + indent + a}" y="${y}" width="${b}" height="10" rx="5" fill="#8A93B8" opacity="0.6"/>`;
     }).join("")}`,
  ),
  keys: svg(
    `<rect width="${W}" height="${H}" fill="url(#s)"/>
     <g transform="translate(70 70) rotate(-8 250 110)">
       <rect width="520" height="220" rx="22" fill="#20313A"/>
       ${Array.from({ length: 4 }, (_, r) =>
         Array.from({ length: 10 }, (_, c) => {
           const accent = (r === 1 && c === 7) || (r === 3 && c === 0);
           return `<rect x="${18 + c * 49}" y="${18 + r * 49}" width="42" height="42" rx="9" fill="${accent ? "#FF8A5B" : "#EDE6DA"}"/>
                   <rect x="${22 + c * 49}" y="${20 + r * 49}" width="34" height="30" rx="7" fill="${accent ? "#FFA27F" : "#FFFFFF"}" opacity="0.8"/>`;
         }).join(""),
       ).join("")}
     </g>`,
    lg("s", ["#9BE3D5", "#4FB3A9"]),
  ),
  alps: svg(
    `<rect width="${W}" height="${H}" fill="url(#s)"/>
     <circle cx="320" cy="250" r="70" fill="#FFF6D5" opacity="0.95"/>
     <path d="M-20 360 L150 140 L230 220 L330 90 L440 230 L520 160 L680 360 Z" fill="#E9EEF7"/>
     <path d="M150 140 L120 180 L165 175 L190 200 L230 220 Z M330 90 L295 140 L335 130 L365 160 L390 165 Z" fill="#FFFFFF"/>
     <path d="${ridge(1.7, 300, 22)}" fill="#6C7A9C"/>`,
    lg("s", ["#FFB86B", "#FFD9A0", "#FFEFD1"]),
  ),
  space: svg(
    `<rect width="${W}" height="${H}" fill="#05050F"/>
     ${Array.from({ length: 70 }, (_, i) => `<circle cx="${(i * 97) % W}" cy="${(i * 61) % H}" r="${(i % 3) * 0.5 + 0.5}" fill="#FFFFFF" opacity="${0.3 + (i % 5) * 0.12}"/>`).join("")}
     <ellipse cx="320" cy="180" rx="190" ry="46" fill="none" stroke="url(#r)" stroke-width="18" opacity="0.95"/>
     <circle cx="320" cy="180" r="62" fill="#000000"/>
     <path d="M140 180 A180 44 0 0 0 500 180" fill="none" stroke="url(#r)" stroke-width="20"/>`,
    `<linearGradient id="r" x1="0" x2="1"><stop offset="0" stop-color="#FF6A00"/><stop offset="0.5" stop-color="#FFD36E"/><stop offset="1" stop-color="#FF6A00"/></linearGradient>`,
  ),
  ocean: svg(
    `<rect width="${W}" height="${H}" fill="url(#s)"/>
     ${[0, 1, 2, 3].map((i) => `<path d="M0 ${170 + i * 45} C 120 ${150 + i * 45}, 220 ${200 + i * 45}, 320 ${175 + i * 45} S 520 ${150 + i * 45}, 640 ${180 + i * 45} V 360 H 0 Z" fill="${["#5FC3E4", "#3AA0D0", "#2079B5", "#145487"][i]}" opacity="0.92"/>`).join("")}`,
    lg("s", ["#D3F1FF", "#9ADBF5"]),
  ),
  desert: svg(
    `<rect width="${W}" height="${H}" fill="url(#s)"/>
     <circle cx="500" cy="110" r="34" fill="#FFF4E0"/>
     <path d="M0 250 C 150 190, 260 280, 400 230 S 600 210, 640 230 V 360 H 0 Z" fill="#E9A25F"/>
     <path d="M0 300 C 180 250, 300 330, 460 280 S 610 280, 640 290 V 360 H 0 Z" fill="#C97B3C"/>`,
    lg("s", ["#F7C59F", "#F4A988", "#E48E7A"]),
  ),
} as const;

export type ThumbName = keyof typeof THUMBS;
