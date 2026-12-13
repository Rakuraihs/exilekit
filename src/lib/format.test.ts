import { describe, expect, it } from 'vitest';
import { compare, modKey, roll, slotOf } from './format';
import type { Item } from './types';

const mod = (values: number[], ranges: ([number, number] | null)[]) => ({ text: '', kind: 'explicit', values, ranges, tier: null, affix: null });

describe('roll', () => {
  it('places a roll in its range and flags corrupted values outside it', () => {
    expect(roll(mod([50], [[40, 60]]))).toMatchObject({ pct: 0.5, out: null });
    expect(roll(mod([64], [[40, 60]]))).toMatchObject({ pct: 1, out: 'above', text: '64 of 40–60' });
    expect(roll(mod([9], [[10, 15]]))).toMatchObject({ pct: 0, out: 'below' });
    expect(roll(mod([1.1], [[1, 1]]))).toMatchObject({ out: 'above', text: '1.1 of 1' });
    expect(roll(mod([1], [[1, 1]]))).toBeNull(); // fixed value, nothing to rate
    expect(roll(mod([64], [null]))).toBeNull(); // plain copy: no ranges
  });
});

describe('modKey', () => {
  it('ignores the numbers so a mod matches at any value', () => {
    expect(modKey('Monsters deal 35% extra Damage as Fire')).toBe(modKey('Monsters deal 20% extra Damage as Fire'));
    expect(modKey('+1.5 metres to range')).toBe('# metres to range');
  });
});

const item = (o: Partial<Item>): Item => ({ class: 'Helmets', rarity: 'Rare', name: '', base: '', stack: null, ilvl: null, level: null, quality: null, waystone_tier: null,
  corrupted: false, unidentified: false, props: { phys: null, ele: [], chaos: null, aps: null, crit: null, armour: null, evasion: null, es: null, block: null, spirit: null }, mods: [], ...o });
const line = (text: string, values: number[]) => ({ text, kind: 'explicit', values, tier: null, affix: null });

describe('compare', () => {
  it('lines up the same stats at any value and sorts by change', () => {
    const mine = item({ mods: [line('+60 to maximum Life', [60]), line('+30% to Fire Resistance', [30])] });
    const next = item({ mods: [line('+90 to maximum Life', [90]), line('+20% to Cold Resistance', [20])] });
    const d = compare(next, mine);
    expect(d.map((x) => [x.label, x.delta])).toEqual([['+# to maximum Life', 30], ['+#% to Fire Resistance', -30], ['+#% to Cold Resistance', 20]]);
    expect(d[1]).toMatchObject({ next: null, mine: 30 });
  });
  it('compares weapon DPS and puts every weapon in one slot', () => {
    const w = (lo: number, hi: number) => item({ class: 'Two Hand Maces', props: { ...item({}).props, phys: [lo, hi], aps: 1 } });
    expect(compare(w(100, 200), w(50, 150))[0]).toMatchObject({ label: 'Physical DPS', delta: 50 });
    const local = { ...w(100, 200), mods: [line('132% increased Physical Damage', [132])] };
    expect(compare(local, w(100, 200))).toEqual([]); // already inside the DPS
    expect(slotOf(w(1, 2))).toBe('Weapon');
    expect(slotOf(item({ class: 'Stackable Currency', rarity: 'Currency' }))).toBeNull();
  });
});
