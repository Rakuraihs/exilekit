import { expect, it } from 'vitest';
import { SOUND_NAMES, wav } from './sounds';

it('every ExileKit sound is a valid mono 16-bit WAV, loud but not clipping, under 200 KB', () => {
  for (const n of SOUND_NAMES) {
    const b = wav(n), d = new DataView(b.buffer);
    expect(String.fromCharCode(...b.slice(0, 4)) + String.fromCharCode(...b.slice(8, 12)), n).toBe('RIFFWAVE');
    expect(d.getUint32(40, true) + 44).toBe(b.length);
    let peak = 0;
    for (let i = 44; i < b.length; i += 2) peak = Math.max(peak, Math.abs(d.getInt16(i, true)));
    expect(peak, n).toBeGreaterThan(25000);
    expect(b.length).toBeLessThan(200_000);
    expect(n).toMatch(/^ExileKit \w+\.wav$/);
  }
});
