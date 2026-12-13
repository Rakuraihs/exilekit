// Game data the app needs besides prices, from RePoE's export of the PoE2 game files (repoe-fork.github.io/poe2,
// MIT). Writes <out>/gems.json: gem id (as in the game's build-planner files) -> in-game name.
// Downloads the 9 MB export only when its version changed; otherwise keeps the copy already on our Pages site.
// Never fails the run: without new data the old file is kept (or none is written).
import { mkdir, writeFile } from 'node:fs/promises';

const out = process.argv[2] ?? 'site/data';
const SRC = 'https://repoe-fork.github.io/poe2';
const OURS = 'https://rakuraihs.github.io/exilekit/data/gems.json';
const json = async (u) => { const r = await fetch(u); if (!r.ok) throw new Error(`${u}: HTTP ${r.status}`); return r.json(); };

await mkdir(out, { recursive: true });
const old = await json(OURS).catch(() => null);
try {
  const vr = await fetch(`${SRC}/version.txt`);
  if (!vr.ok) throw new Error(`version.txt: HTTP ${vr.status}`);
  const version = (await vr.text()).trim();
  if (old?.version === version) {
    await writeFile(`${out}/gems.json`, JSON.stringify(old));
    console.log(`gems.json: unchanged (${version})`);
  } else {
    const items = await json(`${SRC}/base_items.json`);
    const names = Object.fromEntries(Object.entries(items).filter(([, v]) => /Gem/.test(v.item_class ?? '') && v.name).map(([k, v]) => [k, v.name]));
    if (Object.keys(names).length < 100) throw new Error(`only ${Object.keys(names).length} gems`);
    await writeFile(`${out}/gems.json`, JSON.stringify({ version, names }));
    console.log(`gems.json: ${Object.keys(names).length} gems (${version})`);
  }
} catch (e) {
  console.warn(`gems.json: ${e.message}; keeping the old one`);
  if (old) await writeFile(`${out}/gems.json`, JSON.stringify(old));
}
