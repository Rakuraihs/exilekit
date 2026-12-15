import type { Rgba, Tier } from './types';

/** One step of a theme, for the most valuable tier first. Beam/icon colours must be the game's named colours. */
type Step = { bg: string; text: string; border: string; font: number; beam: string; temp?: boolean; icon?: [number, string, string] };
export interface Theme { id: string; name: string; about: string; steps: Step[] }

const s = (bg: string, text: string, border: string, font: number, beam: string, icon?: [number, string, string], temp = false): Step =>
  ({ bg, text, border, font, beam, icon, temp });

// Every theme follows the same build: the top tier inverted (bright label, dark text, white border), then dark
// backgrounds tinted with each tier's own hue, a clear hue step per tier with beam and icon in the same family, and
// soft desaturated tones for the cheapest tiers. Summit Pastel is the reference and the default look.
export const THEMES: Theme[] = [
  { id: 'summit', name: 'Summit Pastel', about: 'Mountain-dusk pinks, violet and teal on night blue.', steps: [
    s('#ff77a8', '#1b1530', '#ffffff', 45, 'Pink', [0, 'Pink', 'Star']),
    s('#1b1530', '#ff77a8', '#ff77a8', 45, 'Pink', [0, 'Pink', 'Diamond']),
    s('#2a1f4f', '#b79cff', '#b79cff', 45, 'Purple', [0, 'Purple', 'Star']),
    s('#1d2a4f', '#5ce1e6', '#5ce1e6', 44, 'Cyan', [1, 'Cyan', 'Triangle']),
    s('#1b2440', '#a6f0c6', '#5fbf8f', 42, 'Green', [1, 'Green', 'Triangle'], true),
    s('#171d33', '#d6d1f5', '#6b6496', 40, '', [2, 'Purple', 'Circle']),
    s('#141829', '#b0abd4', '#4d4870', 38, '', [2, 'Grey', 'Circle']),
  ] },
  { id: 'aurora', name: 'Aurora', about: 'Northern-lights mint, blue and violet on deep night.', steps: [
    s('#7cffcb', '#0b1a1f', '#ffffff', 45, 'Green', [0, 'Green', 'Star']),
    s('#0b1a1f', '#7cffcb', '#7cffcb', 45, 'Green', [0, 'Green', 'Diamond']),
    s('#13203a', '#7aa8ff', '#7aa8ff', 45, 'Blue', [0, 'Blue', 'Star']),
    s('#1d1638', '#c59bff', '#c59bff', 44, 'Purple', [1, 'Purple', 'Triangle']),
    s('#10262a', '#9ff0e0', '#4fb8a6', 42, 'Cyan', [1, 'Cyan', 'Triangle'], true),
    s('#121a24', '#cfe0ea', '#5d7486', 40, '', [2, 'Cyan', 'Circle']),
    s('#10161d', '#a7b6c1', '#46535e', 38, '', [2, 'Grey', 'Circle']),
  ] },
  { id: 'night', name: 'Night', about: 'Neon red, magenta and amber on tinted dark. Easy on the eyes in dark maps.', steps: [
    s('#ff4d5e', '#1a0a10', '#ffffff', 45, 'Red', [0, 'Red', 'Star']),
    s('#2a0b14', '#ff4d5e', '#ff4d5e', 45, 'Red', [0, 'Red', 'Diamond']),
    s('#2a0b26', '#ff6ad5', '#ff6ad5', 45, 'Pink', [0, 'Pink', 'Star']),
    s('#2a170b', '#ffa14d', '#ffa14d', 44, 'Orange', [1, 'Orange', 'Star']),
    s('#26200b', '#ffe066', '#c9a93f', 42, 'Yellow', [1, 'Yellow', 'Circle'], true),
    s('#121a24', '#d0e4f5', '#6c8aa6', 40, '', [2, 'White', 'Circle']),
    s('#10141a', '#a9b8c6', '#4a5866', 38, '', [2, 'Grey', 'Circle']),
  ] },
  { id: 'light', name: 'Light', about: 'Soft pastel labels with deep coloured text. Stands out the most.', steps: [
    s('#ff4d6d', '#ffffff', '#ffffff', 45, 'Red', [0, 'Red', 'Star']),
    s('#fff0f3', '#c9184a', '#c9184a', 45, 'Red', [0, 'Red', 'Diamond']),
    s('#f7e8ff', '#7b2cbf', '#7b2cbf', 45, 'Purple', [0, 'Purple', 'Star']),
    s('#fff1e0', '#c2580a', '#c2580a', 44, 'Orange', [1, 'Orange', 'Star']),
    s('#e8fbf3', '#127a5a', '#127a5a', 42, 'Green', [1, 'Green', 'Circle'], true),
    s('#eef4fb', '#2a4a6b', '#7a99b8', 40, '', [2, 'Blue', 'Circle']),
    s('#e6e9ee', '#4a5160', '#9aa1ad', 38, '', [2, 'Grey', 'Circle']),
  ] },
  { id: 'zen', name: 'Zen', about: 'Calm sage, sand and teal. Beams only on the best drops, small icons.', steps: [
    s('#f1e9d2', '#2d3b36', '#2d3b36', 45, 'Cyan', [0, 'Cyan', 'Moon']),
    s('#1e2e2b', '#f1e9d2', '#c8b98f', 45, 'Cyan', [1, 'Cyan', 'Moon']),
    s('#1f3330', '#8fd3c1', '#8fd3c1', 43, 'Green', [1, 'Green', 'Raindrop'], true),
    s('#23302a', '#c3d9a5', '#7f9a63', 41, '', [2, 'Green', 'Raindrop']),
    s('#2a2a24', '#e0d3a8', '#8f835c', 39, '', [2, 'Brown', 'Circle']),
    s('#1d2221', '#a9b7b1', '#56635e', 37, ''),
    s('#191c1c', '#8e9995', '#444c49', 35, ''),
  ] },
  { id: 'ember', name: 'Ember Gold', about: 'Dark-fantasy gold, ember and ash.', steps: [
    s('#ffd27a', '#2a1606', '#fff4d6', 45, 'Yellow', [0, 'Yellow', 'Star']),
    s('#2a1606', '#ffd27a', '#e0a93a', 45, 'Yellow', [0, 'Yellow', 'Diamond']),
    s('#33120c', '#ff8a5c', '#ff8a5c', 45, 'Orange', [0, 'Orange', 'Star']),
    s('#2b1a0f', '#f2b36b', '#b9803f', 44, 'Orange', [1, 'Orange', 'Kite'], true),
    s('#24190f', '#e6cf9f', '#9a7d4c', 42, 'Brown', [1, 'Brown', 'Kite'], true),
    s('#1c1814', '#c9bba3', '#6b6050', 40, '', [2, 'Brown', 'Circle']),
    s('#171513', '#a39a8c', '#514a42', 38, '', [2, 'Grey', 'Circle']),
  ] },
  { id: 'depths', name: 'Pale Depths', about: 'Deep navy with a pale blue and cyan glow.', steps: [
    s('#e6f4ff', '#0a1a33', '#ffffff', 45, 'White', [0, 'White', 'Star']),
    s('#0a1a33', '#e6f4ff', '#9fd3ff', 45, 'Blue', [0, 'Blue', 'Star']),
    s('#0b2147', '#7cc4ff', '#7cc4ff', 45, 'Blue', [0, 'Blue', 'Diamond']),
    s('#0b2a3a', '#7fe3f0', '#7fe3f0', 44, 'Cyan', [1, 'Cyan', 'Hexagon'], true),
    s('#151f42', '#b9c9ff', '#6f80c9', 42, '', [1, 'Purple', 'Hexagon']),
    s('#0c1828', '#a4b6cc', '#45607f', 40, '', [2, 'Blue', 'Circle']),
    s('#0a1320', '#8597ab', '#33465c', 38, '', [2, 'Grey', 'Circle']),
  ] },
];

export const rgba = (hex: string, a = 255): Rgba => [parseInt(hex.slice(1, 3), 16), parseInt(hex.slice(3, 5), 16), parseInt(hex.slice(5, 7), 16), a];

/**
 * Restyles every ladder (General and each category's own) by rank: a ladder's most valuable tier gets the theme's
 * first step, its cheapest the last, and the steps in between are spread evenly. Floors, names and sounds stay.
 */
export function applyTheme(tiers: Tier[], theme: Theme, exPerDiv: number): Tier[] {
  const floor = (t: Tier) => (t.unit === 'div' ? t.min * exPerDiv : t.min);
  const out = tiers.map((t) => ({ ...t }));
  for (const cat of new Set(tiers.map((t) => t.cat))) {
    const ladder = tiers.map((_, i) => i).filter((i) => tiers[i].cat === cat).sort((a, b) => floor(tiers[b]) - floor(tiers[a]));
    const last = theme.steps.length - 1;
    ladder.forEach((i, r) => {
      const st = theme.steps[ladder.length === 1 ? 0 : Math.round((r * last) / (ladder.length - 1))];
      Object.assign(out[i], {
        bg: rgba(st.bg), text: rgba(st.text), border: rgba(st.border), font: st.font, beam: st.beam, beam_temp: !!st.temp,
        icon_size: st.icon ? st.icon[0] : -1, icon_color: st.icon?.[1] ?? 'White', icon_shape: st.icon?.[2] ?? 'Circle',
      });
      // The bottom tier (from 0) catches every cheap drop: it keeps the theme's colours but stays quiet.
      if (floor(tiers[i]) <= 0) Object.assign(out[i], { beam: '', icon_size: -1 });
    });
  }
  return out;
}
