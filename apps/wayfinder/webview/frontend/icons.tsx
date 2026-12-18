const paths = {
  logo: 'M2 6.5 7.1 19l4.8-9.5L16 19l5.7-13.5M16.8 5.5h4.9v4.7',
  home: 'm3 10 9-7 9 7M5 9v11h14V9M10 20v-6h4v6',
  chat: 'M5 4h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-8l-5 3v-3H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2ZM7 9h10M7 13h7',
  activity: 'M2 13h5l3-8 4 14 3-7h5',
  file: 'M6 3h8l4 4v14H6zM14 3v5h4M9 12h6M9 16h6',
  automation: 'M5 7h14l-3-3m3 3-3 3M19 17H5l3-3m-3 3 3 3M4 8v4m16 0v4',
  box: 'm4 7 3-4h10l3 4v13H4zM4 7h16M10 7v5h4V7',
  shield: 'M12 22s8-4.3 8-11V5l-8-3-8 3v6c0 6.7 8 11 8 11zm0-12v5m0-8v.2',
  sliders: 'M3 6h4m4 0h10M3 12h10m4 0h4M3 18h4m4 0h10M7 4v4h4V4zM13 10v4h4v-4zM7 16v4h4v-4z',
  sidebar: 'M4 4h16v16H4zM9 4v16m7-12-3 4 3 4',
  panel: 'M4 4h16v16H4zm11 0v16',
  search: 'M16 10a6 6 0 1 1-12 0 6 6 0 0 1 12 0Zm-1.5 4.5L21 21',
  sun: 'M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0Zm-4-9v2m0 14v2M3 12h2m14 0h2M5.6 5.6 7 7m10 10 1.4 1.4m0-12.8L17 7M7 17l-1.4 1.4',
  moon: 'M20.5 14.2A8.4 8.4 0 0 1 9.8 3.5a8.8 8.8 0 1 0 10.7 10.7Z',
  layers: 'm12 3 9 5-9 5-9-5zm-9 9 9 5 9-5m-18 4 9 5 9-5',
  down: 'm6 9 6 6 6-6',
  right: 'm9 6 6 6-6 6',
  up: 'm6 15 6-6 6 6',
  arrow: 'M4 12h15m-6-6 6 6-6 6',
  folder: 'M3 6h7l2 2h9v11H3zM3 10h18',
  play: 'm8 5 12 7-12 7z',
  alert: 'M12 4 2.5 20h19zM12 9v4m0 3v.2',
  calendar: 'M4 6h16v14H4zM8 3v5m8-5v5M4 10h16m-12 4h4',
  check: 'm5 12 4 4L19 6',
  done: 'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Zm-13 0 2.5 2.5L16 9',
  clock: 'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Zm-9-5v5l4 2',
  plus: 'M12 5v14M5 12h14',
  close: 'm6 6 12 12M18 6 6 18',
  edit: 'M13 5H5v14h14v-8M10 14l1-4 8-8 3 3-8 8z',
  more: 'M5 12h.1m6.9 0h.1m6.9 0h.1',
  laptop: 'M5 5h14v12H5zM5 17l-3 3h20l-3-3',
  cloud: 'M6 18a4 4 0 1 1 1-7.9 5.5 5.5 0 0 1 10.5.7A3.6 3.6 0 0 1 18 18Z',
  lock: 'M6 11h12v10H6zM8 11V7a4 4 0 1 1 8 0v4M12 15v2',
  chip: 'M6 6h12v12H6zM9 9h6v6H9zM9 3v3m6-3v3M9 18v3m6-3v3M3 9h3m-3 6h3m12-6h3m-3 6h3',
  mic: 'M9 10a3 3 0 0 0 6 0V5a3 3 0 0 0-6 0zm-3 0a6 6 0 0 0 12 0m-6 6v5m-3 0h6',
  send: 'M12 19V5m-6 6 6-6 6 6',
  paperclip: 'm9 13 6-6a2 2 0 0 1 3 3l-8 8a4 4 0 0 1-6-6l8-8',
  star: 'm12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9z',
  branch:
    'M7 5a2 2 0 1 1-4 0 2 2 0 0 1 4 0zm0 14a2 2 0 1 1-4 0 2 2 0 0 1 4 0zm14-14a2 2 0 1 1-4 0 2 2 0 0 1 4 0zM5 7v10m14-10c0 6-14 2-14 10',
  terminal: 'M4 5h16v14H4zm3 4 3 3-3 3m6 0h4',
  link: 'M11 8l3-3a4 4 0 0 1 6 6l-3 3m-4 2-3 3a4 4 0 0 1-6-6l3-3m2 5 6-6',
  archive: 'M4 9h16v12H4zM3 4h18v5H3zm7 9h4',
  pin: 'm15 3 6 6-4 1-2 5-3 1-2-2-5 5m0-9 5-2 1-4 4-1',
  globe: 'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0ZM3 12h18m-9-9c-5 5-5 13 0 18m0-18c5 5 5 13 0 18',
};
export function Icon(props: { name: keyof typeof paths; size?: string }) {
  return (
    <svg class={'icon ' + (props.size ?? '')} viewBox="0 0 24 24" aria-hidden="true">
      <path d={paths[props.name]} />
    </svg>
  );
}
export type Glyph = keyof typeof paths;
