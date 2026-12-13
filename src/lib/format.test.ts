import { describe, expect, it } from 'vitest';
import { modKey, roll } from './format';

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
