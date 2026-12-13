import { describe, expect, it } from 'vitest';
import { applyTheme, THEMES } from './themes';
import type { Tier } from './types';

const COLORS = ['Red', 'Green', 'Blue', 'Brown', 'White', 'Yellow', 'Cyan', 'Grey', 'Orange', 'Pink', 'Purple'];
const SHAPES = ['Circle', 'Diamond', 'Hexagon', 'Square', 'Star', 'Triangle', 'Cross', 'Moon', 'Raindrop', 'Kite', 'Pentagon', 'UpsideDownHouse'];
const tier = (name: string, min: number, unit: 'ex' | 'div', cat = ''): Tier => ({ name, min, unit, cat, font: 30, text: [1, 1, 1, 255],
  border: [1, 1, 1, 255], bg: [1, 1, 1, 255], sound: 4, volume: 120, custom_sound: '', beam: '', beam_temp: false, icon_size: -1, icon_color: 'White', icon_shape: 'Circle' });

describe('themes', () => {
  it('use only colours and shapes the game accepts (a wrong one breaks the whole filter)', () => {
    for (const t of THEMES) for (const st of t.steps) {
      expect(st.beam === '' || COLORS.includes(st.beam), `${t.id} beam ${st.beam}`).toBe(true);
      if (st.icon) expect(COLORS.includes(st.icon[1]) && SHAPES.includes(st.icon[2]) && st.icon[0] >= 0 && st.icon[0] <= 2, t.id).toBe(true);
      for (const c of [st.bg, st.text, st.border]) expect(c).toMatch(/^#[0-9a-f]{6}$/);
    }
  });
  it('style each ladder by rank and keep floors, names and sounds', () => {
    const t = [tier('low', 5, 'ex'), tier('top', 2, 'div'), tier('mid', 30, 'ex'), tier('own', 1, 'ex', 'Runes')];
    const out = applyTheme(t, THEMES[0], 80);
    const first = THEMES[0].steps[0], last = THEMES[0].steps.at(-1)!;
    expect(out[1].beam).toBe(first.beam); // 2 div = 160 ex is the top of General
    expect(out[0].font).toBe(last.font); // 5 ex is the bottom
    expect(out[3].beam).toBe(first.beam); // a one-tier category ladder gets the top look
    expect(out.map((x) => [x.name, x.min, x.unit, x.sound, x.volume])).toEqual(t.map((x) => [x.name, x.min, x.unit, x.sound, x.volume]));
  });
});
