/** ExileKit's own alert sounds: synthesised here as small WAV files (original tones, nothing from the game). */
const RATE = 22050;
type Wave = 'sine' | 'square';
/** freq Hz, start s, decay per s, gain, wave; each note also gets a soft octave partial for a bell-like ring. */
type Note = [number, number, number, number?, Wave?];

const SOUNDS: Record<string, { len: number; notes: Note[]; partials?: number[] }> = {
  chime: { len: 1.4, notes: [[1318.5, 0, 4], [1975.5, 0.12, 3.5]] },
  coin: { len: 0.7, notes: [[1975.5, 0, 25, 0.7], [2637, 0.07, 6]] },
  sparkle: { len: 1, notes: [[1046.5, 0, 6], [1318.5, 0.07, 6], [1568, 0.14, 6], [2093, 0.21, 4.5]] },
  ping: { len: 0.8, notes: [[1568, 0, 6]] },
  gong: { len: 2.6, notes: [[98, 0, 1.6, 1]], partials: [1, 2.76, 5.4, 8.93] },
  toll: { len: 2, notes: [[440, 0, 2.2], [659.3, 0.35, 2.2, 0.7]], partials: [1, 2, 3.01, 4.2] },
  alarm: { len: 0.9, notes: [0, 1, 2, 3, 4, 5].map((k) => [k % 2 ? 660 : 880, k * 0.14, 9, 0.35, 'square'] as Note) },
};
export const SOUND_NAMES = Object.keys(SOUNDS).map((n) => `ExileKit ${n}.wav`);

export function wav(file: string): Uint8Array {
  const s = SOUNDS[file.replace(/^ExileKit | ?\.wav$/g, '')];
  const n = Math.round(s.len * RATE);
  const pcm = new Float32Array(n);
  const partials = s.partials ?? [1, 2];
  for (const [f, start, decay, gain = 1, wave = 'sine'] of s.notes) {
    for (let i = Math.round(start * RATE); i < n; i++) {
      const t = i / RATE - start;
      const env = Math.exp(-t * decay) * Math.min(1, t * 400); // 2.5 ms attack, no click
      let v = 0;
      partials.forEach((m, k) => {
        const x = Math.sin(2 * Math.PI * f * m * t);
        v += (wave === 'square' ? Math.sign(x) * 0.5 : x) / (k * 1.6 + 1);
      });
      pcm[i] += v * env * gain;
    }
  }
  const peak = pcm.reduce((m, v) => Math.max(m, Math.abs(v)), 0) || 1;
  const out = new DataView(new ArrayBuffer(44 + n * 2));
  const str = (o: number, t: string) => [...t].forEach((c, k) => out.setUint8(o + k, c.charCodeAt(0)));
  str(0, 'RIFF'); out.setUint32(4, 36 + n * 2, true); str(8, 'WAVEfmt '); out.setUint32(16, 16, true);
  out.setUint16(20, 1, true); out.setUint16(22, 1, true); out.setUint32(24, RATE, true); out.setUint32(28, RATE * 2, true);
  out.setUint16(32, 2, true); out.setUint16(34, 16, true); str(36, 'data'); out.setUint32(40, n * 2, true);
  pcm.forEach((v, i) => out.setInt16(44 + i * 2, Math.round((v / peak) * 0.9 * 32767), true));
  return new Uint8Array(out.buffer);
}
