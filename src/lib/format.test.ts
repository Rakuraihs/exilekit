import { describe, expect, it } from 'vitest';
import { compare, modKey, roll, slotOf, stageAt, stageDiff } from './format';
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
    expect(slotOf(w(1, 2))).toBe('Weapon');
    expect(compare(local, w(100, 200))).toEqual([]); // already inside the DPS
    const global = { ...w(100, 200), mods: [line('Gain 10% of Damage as Extra Fire Damage', [10])] };
    expect(compare(global, w(100, 200)).map((d) => d.label)).toEqual(['Gain #% of Damage as Extra Fire Damage']);
  });
  it('drops local defence mods but keeps global ones on armour', () => {
    const a = (mods: ReturnType<typeof line>[]) => item({ class: 'Body Armours', props: { ...item({}).props, es: 200 }, mods });
    const d = compare(a([line('+80 to maximum Energy Shield', [80]), line('30% faster start of Energy Shield Recharge', [30])]), a([]));
    expect(d.map((x) => x.label)).toEqual(['#% faster start of Energy Shield Recharge']);
    expect(slotOf(a([]))).toBe('Body Armours');
    expect(slotOf(item({ class: 'Stackable Currency', rarity: 'Currency' }))).toBeNull();
    expect(slotOf(item({ class: 'Charms', rarity: 'Magic' }))).toBeNull();
  });
});

describe('leveling stages', () => {
  const st = (label: string, from: number, skills: [string, ...string[]][], passives = 10) =>
    ({ label, from, to: null, passives, skills: skills.map(([gem, ...supports]) => ({ gem, supports })) });
  const g = { key: 'k', title: 't', author: 'a', link: '', modified: 0, stages: [
    st('1-40', 1, [['Earthquake', 'Rapid Attacks I', 'Short Fuse I'], ['Boneshatter', 'Impact Shockwave']], 74),
    st('41-65', 41, [['Earthquake', 'Rapid Attacks II', 'Short Fuse I'], ['Leap Slam']], 115)] };
  it('picks the stage that has started', () => {
    expect(stageAt(g, 26).cur?.label).toBe('1-40');
    expect(stageAt(g, 26).next?.label).toBe('41-65');
    expect(stageAt(g, 41).cur?.label).toBe('41-65');
    expect(stageAt(g, 41).next).toBeNull();
  });
  it('lists new, dropped and swapped gems', () => {
    expect(stageDiff(g.stages[0], g.stages[1])).toEqual({
      added: [{ gem: 'Leap Slam', supports: [] }], dropped: ['Boneshatter'],
      changed: [{ gem: 'Earthquake', add: ['Rapid Attacks II'], drop: ['Rapid Attacks I'] }], passives: 41,
    });
  });
});
