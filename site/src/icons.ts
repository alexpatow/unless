const icons = {
  arrow: '<path d="M3 12h17m-7-7 7 7-7 7"/>',
  left: '<path d="M21 12H4m7-7-7 7 7 7"/>',
  external: '<path d="M5 19 19 5M5 5h14v14"/>',
  search: '<circle cx="10.5" cy="10.5" r="7"/><path d="m16 16 5 5"/>',
  close: '<path d="m5 5 14 14m0-14L5 19"/>',
  menu: '<path d="M3 7h18M3 17h18"/>',
  copy: '<rect x="8" y="8" width="12" height="13" rx="2"/><path d="M16 5V3H4v13h1"/>',
  down: '<path d="m6 9 6 6 6-6"/>',
};

export function icon(name: keyof typeof icons, size = 17) {
  return `<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor"
    stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${icons[name]}</svg>`;
}
