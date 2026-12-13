import { describe, expect, it } from 'vitest';
import { forecast } from './forecast';
import { median, neighbours, num, price, toDiv } from './format';

const rates = { exalted: 80, chaos: 20 };

describe('forecast', () => {
  it('projects a steady hourly rise', () => {
    const times = Array.from({ length: 48 }, (_, i) => i * 3600);
    const values = times.map((_, i) => 100 * Math.pow(1.01, i));
    const f = forecast(times, values)!;
    expect(f.basis).toBe('hourly');
    expect(f.dir).toBe('up');
    expect(f.pct24).toBeCloseTo((Math.pow(1.01, 24) - 1) * 100, 5);
    expect(f.confidence).toBeGreaterThan(0.9);
  });
  it('falls back to the daily sparkline, then to nothing', () => {
    expect(forecast([], [], [null, null, 0, -5, -10, -15, -20])!.dir).toBe('down');
    expect(forecast([], [], [null, null, null, null, null, 0, 5])).toBeNull();
  });
  it('calls noise flat', () => {
    const times = Array.from({ length: 24 }, (_, i) => i * 3600);
    expect(forecast(times, times.map((_, i) => (i % 2 ? 101 : 99)))!.dir).toBe('flat');
  });
});

describe('format', () => {
  it('formats prices adaptively', () => {
    expect(price(2.5, rates)).toBe('2.5 div');
    expect(price(0.5, rates)).toBe('40 ex');
    expect(price(null, rates)).toBe('—');
    expect(num(0.123)).toBe('0.12');
    expect(toDiv(40, 'exalted', rates)).toBe(0.5);
    expect(toDiv(1, 'mirror', rates)).toBeNull();
    expect(median([3, 1, 2, 10])).toBe(2.5);
  });
});

describe('neighbours', () => {
  const c = (id: string, value: number, change: number, volume = 100) => ({ id, name: id, value, change, volume, spark: [] });
  const list = [c('divine', 1, 10), c('chaos', 0.055, 0), c('exalted', 0.0127, -50), c('regal', 0.002, 0), c('shard', 0.5, 0, 0)];
  it('picks the nearest traded currency above and below, skipping thin markets', () => {
    const n = neighbours(list[2], list, { 'Currency/exalted': -10, 'Currency/chaos': 0 });
    expect(n.up?.other.id).toBe('chaos');
    expect(n.down?.other.id).toBe('regal');
    expect(n.up!.rate).toBeCloseTo(0.0127 / 0.055);
    expect(n.up!.ch24).toBeCloseTo(-10);
    expect(n.down!.ch7).toBeCloseTo(-50);
    expect(neighbours(list[1], list, {}).up?.other.id).toBe('divine'); // 0.5-div shard has no volume
  });
});
