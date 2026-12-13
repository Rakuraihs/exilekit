export interface Forecast {
  /** Expected change over the next 24 h, in %. */
  pct24: number;
  /** 0..1: fit quality x amount of data. */
  confidence: number;
  dir: 'up' | 'down' | 'flat';
  basis: 'hourly' | 'daily';
}

/**
 * Trend projection, not a prediction of the future: a least-squares line through log(price) over the last
 * 48 h of hourly points (or poe.ninja's daily sparkline when history is still short), extended 24 h.
 */
export function forecast(times: number[], values: (number | null)[], spark?: (number | null)[]): Forecast | null {
  const cut = (times[times.length - 1] ?? 0) - 48 * 3600;
  const pts: [number, number][] = [];
  times.forEach((t, i) => {
    const v = values[i];
    if (t >= cut && v != null && v > 0) pts.push([t / 3600, Math.log(v)]);
  });
  if (pts.length >= 6) return fit(pts, 24, 'hourly', pts.length / 24);
  // Daily sparkline: cumulative % change per day.
  const d: [number, number][] = [];
  (spark ?? []).forEach((v, i) => { if (v != null) d.push([i, Math.log(1 + v / 100)]); });
  if (d.length >= 3) return fit(d, 1, 'daily', d.length / 7);
  return null;
}

function fit(pts: [number, number][], ahead: number, basis: Forecast['basis'], amount: number): Forecast {
  const n = pts.length;
  const mx = pts.reduce((s, p) => s + p[0], 0) / n;
  const my = pts.reduce((s, p) => s + p[1], 0) / n;
  let sxy = 0, sxx = 0, syy = 0;
  for (const [x, y] of pts) { sxy += (x - mx) * (y - my); sxx += (x - mx) ** 2; syy += (y - my) ** 2; }
  const slope = sxx ? sxy / sxx : 0;
  const r2 = sxx && syy ? (sxy * sxy) / (sxx * syy) : 0;
  const pct24 = (Math.exp(slope * ahead) - 1) * 100;
  const confidence = Math.max(0, Math.min(1, r2 * Math.min(1, amount)));
  const dir = Math.abs(pct24) < 2 || confidence < 0.15 ? 'flat' : pct24 > 0 ? 'up' : 'down';
  return { pct24, confidence, dir, basis };
}
