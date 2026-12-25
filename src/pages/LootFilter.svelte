<script lang="ts">
  import { api } from '../lib/api';
  import { ago, num } from '../lib/format';
  import { app, rates, saveSettings } from '../lib/store.svelte';
  import { applyTheme, THEMES, type Theme } from '../lib/themes';
  import { SOUND_NAMES, wav } from '../lib/sounds';
  import type { FilterEntry, FilterInfo, FilterProfile, Rgba, Tier } from '../lib/types';

  let info = $state<FilterInfo | null>(null);
  let groups = $state<FilterEntry[][]>([]);
  let hidden = $state<FilterEntry[]>([]);
  let showHidden = $state(false);
  let msg = $state('');
  let fileQuery = $state('');
  let section = $state(''); // '' = General ladder, else a poe.ninja category type
  let showAll = $state<Record<number, boolean>>({});
  let soundError = $state('');
  let active = $state(0);
  let newName = $state('');
  let newFrom = $state('');
  let creating = $state(false);
  let confirmDelete = $state(false);
  let themed = $state('');

  const s = $derived(app.settings!);
  const profiles = $derived(s.filter_profiles);
  const prof = $derived(profiles[Math.min(active, profiles.length - 1)]);
  const tiers = $derived(prof.tiers);
  /** Which profile already has a filter (a filter can be in one profile only). */
  const ownerOf = (f: string) => profiles.findIndex((p) => p.sources.includes(f));
  const anySources = $derived(profiles.some((p) => p.sources.length));
  const rate = $derived(rates().exalted || 1);
  const floorEx = (t: Tier) => (t.unit === 'div' ? t.min * rate : t.min);
  const cats = $derived(app.econ?.snapshot.categories ?? []);
  const catGroups = $derived([...new Set(cats.map((c) => c.group))]);
  const hasOwn = (type: string) => tiers.some((t) => t.cat === type);
  /** The category's map icon shape; in General the tier's own (used by categories without one). */
  const shapeOf = (t: Tier) => (section && prof.shapes?.[section]) || t.icon_shape;
  const setShape = (shape: string) => {
    const shapes = { ...prof.shapes };
    if (shape) shapes[section] = shape; else delete shapes[section];
    saveProfile({ shapes });
  };
  const missingSounds = $derived(SOUND_NAMES.filter((n) => !info?.sounds.includes(n)));
  async function installSounds() {
    soundError = '';
    try {
      for (const n of missingSounds) await api.addSound(n, Array.from(wav(n)));
      await loadInfo();
    } catch (err) { soundError = String(err); }
  }
  /** The section's tiers (indices into `tiers`), highest floor first, as the filter applies them. */
  const shown = $derived(tiers.map((_, i) => i).filter((i) => tiers[i].cat === section).sort((a, b) => floorEx(tiers[b]) - floorEx(tiers[a])));
  const usesGeneral = $derived(section !== '' && !hasOwn(section));
  const sectionLabel = $derived(section ? (cats.find((c) => c.type === section)?.label ?? section) : 'General');
  const files = $derived((info?.files ?? []).filter((f) => f.toLowerCase().includes(fileQuery.toLowerCase())));

  const loadInfo = async () => (info = await api.filterInfo());
  async function pickDir() {
    const d = await api.pickFilterDir();
    if (d) { await saveSettings({ filter_dir: d }); await loadInfo(); }
  }
  async function autoDir() { await saveSettings({ filter_dir: '' }); await loadInfo(); }
  $effect(() => { loadInfo(); });
  $effect(() => {
    void JSON.stringify([prof, app.econ?.snapshot.updatedAt]);
    api.filterPreview(Math.min(active, profiles.length - 1)).then((g) => { groups = g.tiers; hidden = g.hidden; });
  });

  const levels = $derived(info?.levels ?? []);
  /** Ticked filters that don't say their FilterBlade level: only prices can be made strict there. */
  const noLevel = $derived(prof.sources.filter((f) => info?.source_levels[f] === undefined));
  const sourceLevels = $derived([...new Set(prof.sources.map((f) => info?.source_levels[f]).filter((l) => l !== undefined))].map((l) => levels[l]?.[0]));
  const bare = (f: string) => f.replace(/\.filter$/, '');

  const saveProfile = (patch: Partial<FilterProfile>) =>
    saveSettings({ filter_profiles: profiles.map((p, j) => (j === active ? { ...p, ...patch } : p)) });
  const saveTiers = (t: Tier[]) => saveProfile({ tiers: t });
  async function useTheme(th: Theme) {
    await saveTiers(applyTheme($state.snapshot(tiers) as Tier[], th, rate));
    themed = th.name;
  }
  function addProfile() {
    saveSettings({ filter_profiles: [...profiles, { name: `Build ${profiles.length + 1}`, sources: [], skip: [], strict: prof.strict, shapes: { ...prof.shapes }, tiers: structuredClone($state.snapshot(prof.tiers)) }] });
    active = profiles.length;
    section = '';
  }
  function removeProfile() {
    if (!confirmDelete) { confirmDelete = true; return; }
    saveSettings({ filter_profiles: profiles.filter((_, j) => j !== active) });
    active = 0;
    confirmDelete = false;
  }
  async function createFilter() {
    msg = '';
    try {
      const f = await api.createFilter(newName, newFrom || null);
      await loadInfo();
      await saveProfile({ sources: [...prof.sources, f] });
      newName = ''; newFrom = ''; creating = false;
      msg = `Created ${f} in the game's filter folder and ticked it in “${prof.name}”.`;
    } catch (e) { msg = String(e); }
  }
  const set = (i: number, patch: Partial<Tier>) => saveTiers(tiers.map((t, j) => (j === i ? { ...t, ...patch } : t)));
  const remove = (i: number) => saveTiers(tiers.filter((_, j) => j !== i));
  function add() {
    const own = shown.map((i) => tiers[i]);
    const low = own.length ? own[own.length - 1] : null;
    const t: Tier = { name: 'New tier', min: low ? Math.max(1, Math.round(low.min / 2)) : 1, unit: low?.unit ?? 'ex', cat: section, font: 38,
      text: [220, 220, 220, 255], border: [150, 150, 150, 255], bg: [30, 30, 30, 230], sound: 0, volume: 300, custom_sound: '',
      beam: '', beam_temp: true, icon_size: -1, icon_color: 'White', icon_shape: 'Circle' };
    saveTiers([...tiers, t]);
  }
  /** A General tier from 0 is the bottom tier: every priced item reaches it, and it also catches every currency, unique and gem. */
  const hasBottom = $derived(tiers.some((t) => t.cat === '' && t.min <= 0));
  const addBottom = () => saveTiers([...tiers, { name: 'Everything else', min: 0, unit: 'ex', cat: '', font: 34,
    text: [200, 200, 200, 255], border: [90, 90, 90, 255], bg: [20, 20, 20, 220], sound: 0, volume: 300, custom_sound: '',
    beam: '', beam_temp: false, icon_size: -1, icon_color: 'White', icon_shape: 'Circle' }]);
  /** Give a category its own ladder, starting as a copy of General. */
  const customise = () => saveTiers([...tiers, ...tiers.filter((t) => t.cat === '').map((t) => ({ ...t, cat: section }))]);
  const useGeneral = () => saveTiers(tiers.filter((t) => t.cat !== section));
  /** Every group a profile can price: each poe.ninja category plus gold (by pile size) and chance bases. */
  const allGroups = $derived([...cats.map((c) => ({ type: c.type, label: c.label })), { type: 'Gold', label: 'Gold piles' }, { type: 'ChanceBases', label: 'Chance bases' }, { type: 'CraftingBases', label: 'Crafting bases (white, item level 75+)' }]);
  const toggleCat = (type: string) =>
    saveProfile({ skip: prof.skip.includes(type) ? prof.skip.filter((t) => t !== type) : [...prof.skip, type] });
  const toggleFile = (f: string) =>
    saveProfile({ sources: prof.sources.includes(f) ? prof.sources.filter((x) => x !== f) : [...prof.sources, f] });

  async function buildNow() {
    msg = '';
    try { msg = 'Written: ' + (await api.writeFilter()).join(', '); } catch (e) { msg = String(e); }
    await loadInfo();
  }

  async function pickSound(e: Event & { currentTarget: HTMLInputElement }, i: number) {
    soundError = '';
    const f = e.currentTarget.files?.[0];
    e.currentTarget.value = '';
    if (!f) return;
    try {
      const name = await api.addSound(f.name, Array.from(new Uint8Array(await f.arrayBuffer())));
      await loadInfo();
      set(i, { custom_sound: name });
    } catch (err) { soundError = String(err); }
  }
  let audio: AudioContext | null = null;
  let playNote = $state<{ i: number; text: string } | null>(null);
  /** Plays a sound file at the tier's volume. Game volume runs 0-300 with 100 as normal, so gain = volume / 100. */
  async function play(t: Tier, i: number) {
    playNote = null;
    if (!t.custom_sound && !t.sound) { playNote = { i, text: 'No sound picked for this tier.' }; return; }
    try {
      // Game sounds come straight from your Path of Exile 2 install; your own sounds from the filter folder.
      const bytes = t.custom_sound ? await api.soundFile(t.custom_sound) : await api.gameSound(t.sound);
      if (!bytes) {
        playNote = { i, text: t.custom_sound ? `${t.custom_sound} is no longer in the filter folder.` : 'Game sounds play only in the ExileKit app (read from your game install).' };
        return;
      }
      audio ??= new AudioContext();
      const src = audio.createBufferSource();
      src.buffer = await audio.decodeAudioData(bytes.slice(0));
      const gain = audio.createGain();
      gain.gain.value = t.volume / 100;
      src.connect(gain).connect(audio.destination);
      src.start();
    } catch (err) { playNote = { i, text: String(err) }; }
  }


  const hex = (c: Rgba) => '#' + c.slice(0, 3).map((v) => v.toString(16).padStart(2, '0')).join('');
  const fromHex = (h: string, a: number): Rgba => [parseInt(h.slice(1, 3), 16), parseInt(h.slice(3, 5), 16), parseInt(h.slice(5, 7), 16), a];
  const css = (c: Rgba) => `rgba(${c[0]},${c[1]},${c[2]},${(c[3] / 255).toFixed(2)})`;
  const inUnit = (ex: number, unit: string) => (unit === 'div' ? `${num(ex / rate)} div` : `${num(ex)} ex`);
  /** "1 – 5 div": from this tier's floor up to the next tier above it in the same section. */
  function range(k: number) {
    const t = tiers[shown[k]];
    const above = k > 0 ? tiers[shown[k - 1]] : null;
    const lo = `${num(t.min)} ${t.unit}`;
    if (!above) return `${lo} and up`;
    return above.unit === t.unit ? `${num(t.min)} – ${num(above.min)} ${t.unit}` : `${lo} – ${num(above.min)} ${above.unit}`;
  }
  const named: Record<string, string> = { Red: '#ff3b3b', Green: '#4cd964', Blue: '#3d7bff', Brown: '#a0632a', White: '#ffffff', Yellow: '#ffd23f',
    Cyan: '#3fe0e0', Grey: '#9a9a9a', Orange: '#ff9a2e', Pink: '#ff7ac8', Purple: '#b06bff' };
  const glyph: Record<string, string> = { Circle: '●', Diamond: '◆', Hexagon: '⬢', Square: '■', Star: '★', Triangle: '▲', Cross: '✚', Moon: '☾',
    Raindrop: '⬮', Kite: '⬥', Pentagon: '⬟', UpsideDownHouse: '⯆' };
  const entryLabel = (e: FilterEntry) => (e.kind === 'unique' ? `${e.base} · ${e.name}` : e.kind === 'gem' ? `${e.base} lv ${e.level}` : e.name);
  const tierItems = (i: number) => groups[i] ?? [];
</script>

<div class="page">
  <h1>Loot Filter</h1>
  <p class="muted lead">ExileKit writes a copy of each filter you tick with price tiers on top. Items are grouped by today's poe.ninja price and regrouped every time prices update. Items below your lowest tier keep your filter's own look unless you add a tier from 0. Strictness hides cheap drops, as on FilterBlade. Your filter files are never changed. A filter can't print prices on labels, so each tier's look is the price tag. Rares can't be priced by a filter: use the price check for those.</p>

  <div class="panel box">
    {#if !info}
      <div class="skeleton" style="height: 60px"></div>
    {:else if !info.dir}
      <p class="error">{s.filter_dir ? `The filter folder you picked (${s.filter_dir}) is gone.` : "Path of Exile 2's filter folder (Documents\\My Games\\Path of Exile 2) was not found."}</p>
      <div class="row wrap">
        <button class="primary" onclick={pickDir}>Pick the filter folder…</button>
        {#if s.filter_dir}<button class="ghost" onclick={autoDir}>Find it automatically</button>{/if}
      </div>
    {:else}
      <div class="row wrap dir">
        <span class="muted grow" title={info.dir}>Filter folder: {info.dir}</span>
        <button class="ghost sm" onclick={pickDir}>Change…</button>
        {#if s.filter_dir}<button class="ghost sm" onclick={autoDir} title="Use Documents\My Games\Path of Exile 2">Automatic</button>{/if}
      </div>
      <div class="row wrap profiles" role="tablist" aria-label="Profiles">
        {#each profiles as p, j (j)}
          <button role="tab" aria-selected={j === active} class:on={j === active} onclick={() => { active = j; section = ''; confirmDelete = false; }}>{p.name} <span class="muted">({p.sources.length})</span></button>
        {/each}
        <button class="ghost" onclick={addProfile} title="New profile, starting with a copy of this profile's tiers">+ Profile</button>
        <span class="grow"></span>
        <label class="check"><input type="checkbox" checked={s.filter_auto} disabled={!anySources} onchange={(e) => saveSettings({ filter_auto: e.currentTarget.checked })} /> Rebuild all when prices update (hourly)</label>
        <button class="primary" disabled={!anySources} onclick={buildNow}>Build all now</button>
      </div>
      {#if info.rejected}
        <p class="error" role="alert">⚠ The last time Path of Exile 2 loaded “{info.rejected.replace(/\.filter$/, '')}” it failed, so it shows loot unfiltered. Usually a game patch renamed item bases your source filter still uses. Update your source filter (e.g. re-download it from FilterBlade), then Build all now and press reload next to the filter in game.</p>
      {/if}
      <div class="row wrap">
        <input class="pname" value={prof.name} aria-label="Profile name" onchange={(e) => saveProfile({ name: e.currentTarget.value.trim() || prof.name })} />
        <span class="muted grow">Tick the filters this profile builds. Each profile has its own tiers below.</span>
        <button class="ghost sm" onclick={() => (creating = !creating)}>+ New filter</button>
        {#if profiles.length > 1}<button class="ghost sm" onclick={removeProfile}>{confirmDelete ? `Really delete “${prof.name}”?` : 'Delete profile'}</button>{/if}
      </div>
      {#if creating}
        <div class="row wrap newf fade-in">
          <input placeholder="New filter name, e.g. Spark Stormweaver - Maps" bind:value={newName} aria-label="New filter name" style="flex:1; min-width:260px" />
          <select bind:value={newFrom} aria-label="Start from">
            <option value="">Start empty (game look + price tiers)</option>
            {#each info.files as f (f)}<option value={f}>Copy of {f.replace(/\.filter$/, '')}</option>{/each}
          </select>
          <button class="primary sm" disabled={!newName.trim()} onclick={createFilter}>Create in game folder</button>
        </div>
      {/if}
      <input type="search" placeholder="Search your filters…" bind:value={fileQuery} aria-label="Search filters" class="search" />
      <div class="files">
        {#each files as f (f)}
          {@const owner = ownerOf(f)}
          {@const taken = owner >= 0 && owner !== active}
          <label class="check file" class:taken title={taken ? `In profile “${profiles[owner].name}”` : f}>
            <input type="checkbox" checked={prof.sources.includes(f)} disabled={taken} onchange={() => toggleFile(f)} />
            {f.replace(/\.filter$/, '')}{#if taken} <span class="muted">· {profiles[owner].name}</span>{/if}
          </label>
        {:else}
          <p class="muted">No filter matches “{fileQuery}”.</p>
        {/each}
      </div>
      {#if info.status}
        <p class="muted">Last built {ago(info.status.at)}{#if info.status.written.length}: {info.status.written.join(', ')}{/if}</p>
        {#each info.status.errors as e (e)}<p class="error">⚠ {e}</p>{/each}
      {/if}
      {#if msg}<p class="muted">{msg}</p>{/if}
      {#if anySources}<p class="muted">In game: Options → Game → Item Filter → pick the “… (ExileKit)” version of your filter. After a rebuild press reload next to it; the game reads the file only when it is picked or reloaded.</p>{/if}
    {/if}
  </div>

  {#if info?.dir}
    <div class="panel box">
      <div class="row wrap"><h2 class="grow">Strictness</h2><span class="muted">How much “{prof.name}” hides. Same levels as FilterBlade.</span></div>
      <div class="row wrap levels" role="radiogroup" aria-label="Strictness">
        {#each [['', 'Off'], ['auto', 'Same as my filter'], ...levels.map((l, n) => [String(n), l[0]])] as [v, name] (v)}
          <label class:on={prof.strict === v}><input type="radio" name="strict" value={v} checked={prof.strict === v} onchange={() => saveProfile({ strict: v })} /> {name}</label>
        {/each}
      </div>
      {#if prof.strict === ''}
        <p class="muted">Off: your filter decides what is hidden, and a tier from 0 shows every currency, unique and gem, even ones your filter hides.</p>
      {:else}
        <p class="muted">
          {#if prof.strict === 'auto'}Uses each filter's own level{#if sourceLevels.length}{' '}({sourceLevels.join(', ')}){/if}.{:else}Gear, rares, uniques, gems, waystones and gold follow FilterBlade's {levels[+prof.strict]?.[0]} rules.{#if levels[+prof.strict]?.[1]}{' '}Currency and other stackables under {levels[+prof.strict][1]} ex are hidden in maps, unless the stack is worth more. Exalted Orbs always show.{/if}{/if}
          Anything that reaches one of your price tiers always shows with that look.
        </p>
        {#if noLevel.length}<p class="note">{noLevel.map(bare).join(', ')}: not a NeverSink or FilterBlade filter, so {prof.strict === 'auto' ? 'nothing extra is hidden there. Pick a level to hide cheap stackables.' : "only stackables can be hidden there. Gear keeps your filter's own rules."}</p>{/if}
        {#if hidden.length}
          <div class="items">
            <div class="muted">{hidden.length} item{hidden.length === 1 ? '' : 's'} hidden at today's prices</div>
            <div class="list">
              {#each showHidden ? hidden : hidden.slice(0, 18) as e (e.category + e.name)}<span class="chip" title={e.category}>{e.name} <b class="gold">{inUnit(e.ex, 'ex')}</b></span>{/each}
              {#if hidden.length > 18}<button class="ghost sm" onclick={() => (showHidden = !showHidden)}>{showHidden ? 'Show less' : `Show all ${hidden.length}`}</button>{/if}
            </div>
          </div>
        {/if}
        <p class="muted">Press “Build all now”, then reload the filter in game.</p>
      {/if}
    </div>
  {/if}

  <div class="panel box">
    <div class="row wrap"><h2 class="grow">Themes</h2><span class="muted">Restyles every tier of “{prof.name}” by rank. Price floors, names and sounds stay.</span></div>
    <div class="themes">
      {#each THEMES as th (th.id)}
        <button class="theme" onclick={() => useTheme(th)} title={th.about} aria-label="Apply theme {th.name}">
          <span class="sw">{#each th.steps.slice(0, 5) as st, k (k)}<i style="background:{st.bg}; border-color:{st.border}; color:{st.text}">a</i>{/each}</span>
          <b>{th.name}</b><span class="muted about">{th.about}</span>
        </button>
      {/each}
    </div>
    {#if themed}<p class="muted">Applied {themed}. Press “Build all now” (or wait for the hourly rebuild) to write it.</p>{/if}
  </div>

  <div class="layout">
    <aside class="panel">
      <button class="sec" class:on={section === ''} onclick={() => (section = '')}><b>General</b><span class="muted">all categories</span></button>
      {#each catGroups as g (g)}
        <div class="glabel muted">{g}</div>
        {#each cats.filter((c) => c.group === g) as c (c.type)}
          <button class="sec" class:on={section === c.type} class:off={prof.skip.includes(c.type)} onclick={() => (section = c.type)}>
            {c.label}
            {#if prof.skip.includes(c.type)}<span class="tag">off</span>{:else if hasOwn(c.type)}<span class="tag gold">own tiers</span>{/if}
          </button>
        {/each}
      {/each}
    </aside>

    <div class="tiers">
      <div class="row wrap">
        <h2 class="grow">{sectionLabel}</h2>
        {#if section}
          <label class="check"><input type="checkbox" checked={!prof.skip.includes(section)} onchange={() => toggleCat(section)} /> Price tiers on</label>
          <label class="row nowrap" title="Every tier's map icon for this category takes this shape; the tier sets its colour and size">Map icon shape
            <select value={prof.shapes?.[section] ?? ''} onchange={(e) => setShape(e.currentTarget.value)}>
              <option value="">Tier's shape</option>{#each info?.shapes ?? [] as c (c)}<option value={c}>{glyph[c]} {c}</option>{/each}
            </select>
          </label>
          {#if usesGeneral}<button onclick={customise}>Customise for {sectionLabel}</button>{:else}<button class="ghost" onclick={useGeneral}>Use General instead</button>{/if}
        {/if}
        {#if !usesGeneral}<button onclick={add}>+ Add tier</button>{/if}
      </div>
      {#if section === ''}<p class="muted">General applies to every category that has no tiers of its own. Change it, add tiers, or pick a category on the left to give it its own. Map icons: the tier sets the colour and size (colour = price), each category sets the shape (uniques ★, gems ▲, runes and soul cores ◆, Breach ⬢, Abyss ☾…). Gold piles take a General tier's look by size (5000+, 2000+, any with a tier from 0), and white bases of a unique worth 1 div or more get a green chance-base label. A unique base worth 1 div or more that a cheaper unique shares gets an orange label on black, with its tier's sound, beam and icon: identify it to know.</p>
        <div class="groups" role="group" aria-label="Groups this profile prices">
          <span class="muted">Groups (untick one to leave it to your own filter):</span>
          {#each allGroups as g (g.type)}<label class="check"><input type="checkbox" checked={!prof.skip.includes(g.type)} onchange={() => toggleCat(g.type)} /> {g.label}</label>{/each}
        </div>
        {#if !hasBottom}<div class="row wrap"><p class="muted grow">Items cheaper than your lowest tier keep your filter's own look. A tier from 0 covers every {prof.strict ? 'priced item your strictness does not hide' : 'item instead: all currencies, uniques, gems and gold, priced or not'}.</p><button onclick={addBottom}>+ Cover every item</button></div>{/if}
      {/if}
      {#if soundError}<p class="error">{soundError}</p>{/if}

      {#if usesGeneral}
        <p class="muted">{sectionLabel} uses the General tiers. Press “Customise” to give it its own, starting as a copy of General.</p>
      {:else}
        {#each shown as i, k (i)}
          {@const t = tiers[i]}
          {@const items = tierItems(i)}
          <div class="panel box tier">
            <div class="preview">
              <div class="drop" style="color:{css(t.text)}; border-color:{css(t.border)}; background:{css(t.bg)}; font-size:{8 + t.font * 0.36}px">{items[0] ? entryLabel(items[0]).split(' · ')[0] : t.name}</div>
              <div class="fx muted">
                <span class="range">{range(k)}</span>
                {#if t.beam}<span><i class="beam" style="background:linear-gradient({named[t.beam]}, transparent)"></i>{t.beam}{t.beam_temp ? ' (on drop)' : ''} beam</span>{/if}
                {#if t.icon_size >= 0}<span><b style="color:{named[t.icon_color]}; font-size:{18 - t.icon_size * 4}px">{glyph[shapeOf(t)]}</b> map icon</span>{/if}
                {#if t.custom_sound}<span>🔊 {t.custom_sound}</span>{:else if t.sound}<span>🔊 game sound {t.sound}</span>{/if}
              </div>
            </div>

            <div class="edit">
              <div class="row wrap">
                <input class="name" value={t.name} aria-label="Tier name" onchange={(e) => set(i, { name: e.currentTarget.value })} />
                <label class="row nowrap">From <input type="number" min="0" step="any" value={t.min} style="width:80px" onchange={(e) => set(i, { min: Math.max(0, +e.currentTarget.value || 0) })} />
                  <select value={t.unit} aria-label="Unit" onchange={(e) => set(i, { unit: e.currentTarget.value as 'ex' | 'div' })}><option value="ex">Exalted</option><option value="div">Divine</option></select>
                </label>
                <span class="grow"></span>
                <button class="ghost sm" aria-label="Delete tier" onclick={() => remove(i)}>Delete</button>
              </div>
              <div class="row wrap">
                <label class="row nowrap">Text <input type="color" value={hex(t.text)} onchange={(e) => set(i, { text: fromHex(e.currentTarget.value, t.text[3]) })} /></label>
                <label class="row nowrap">Border <input type="color" value={hex(t.border)} onchange={(e) => set(i, { border: fromHex(e.currentTarget.value, t.border[3]) })} /></label>
                <label class="row nowrap">Background <input type="color" value={hex(t.bg)} onchange={(e) => set(i, { bg: fromHex(e.currentTarget.value, t.bg[3]) })} /></label>
                <label class="row nowrap">Opacity <input type="range" min="0" max="255" value={t.bg[3]} onchange={(e) => set(i, { bg: [t.bg[0], t.bg[1], t.bg[2], +e.currentTarget.value] })} /></label>
                <label class="row nowrap">Size <input type="range" min="18" max="45" value={t.font} onchange={(e) => set(i, { font: +e.currentTarget.value })} /> {t.font}</label>
              </div>
              <div class="row wrap">
                <label class="row nowrap">Sound
                  <select value={t.custom_sound ? 'file:' + t.custom_sound : String(t.sound)} aria-label="Sound"
                    onchange={(e) => { const v = e.currentTarget.value; set(i, v.startsWith('file:') ? { custom_sound: v.slice(5) } : { custom_sound: '', sound: +v }); }}>
                    <option value="0">None</option>
                    <optgroup label="Game sounds (▶ plays them from your game install)">{#each Array.from({ length: 16 }, (_, k) => k + 1) as n (n)}<option value={String(n)}>Game sound {n}</option>{/each}</optgroup>
                    {#if info?.sounds.length}<optgroup label="ExileKit and your sounds (▶ plays them)">{#each info.sounds as f (f)}<option value={'file:' + f}>{f}</option>{/each}</optgroup>{/if}
                  </select>
                </label>
                <button class="sm" title="Play at this tier's volume" aria-label="Play sound" onclick={() => play(t, i)}>▶</button>
                {#if missingSounds.length}<button class="sm" title="Puts ExileKit's own alert sounds (chime, coin, sparkle, ping, gong, toll, alarm) in your filter folder" onclick={installSounds}>Get ExileKit sounds</button>{/if}
                <label class="sm button-like" title="Copy an .mp3, .wav or .ogg into your filter folder and use it">Add sound…<input type="file" accept=".mp3,.wav,.ogg,audio/*" hidden onchange={(e) => pickSound(e, i)} /></label>
                {#if t.sound || t.custom_sound}<label class="row nowrap">Volume <input type="range" min="0" max="300" value={t.volume} onchange={(e) => set(i, { volume: +e.currentTarget.value })} /> {t.volume}</label>{/if}
              </div>
              {#if playNote?.i === i}<p class="note fade-in">{playNote.text}</p>{/if}
              <div class="row wrap">
                <label class="row nowrap">Beam
                  <select value={t.beam} onchange={(e) => set(i, { beam: e.currentTarget.value })}>
                    <option value="">None</option>{#each info?.colors ?? [] as c (c)}<option value={c}>{c}</option>{/each}
                  </select>
                </label>
                {#if t.beam}<label class="check"><input type="checkbox" checked={t.beam_temp} onchange={(e) => set(i, { beam_temp: e.currentTarget.checked })} /> only on drop</label>{/if}
                <label class="row wrap icon-pick">Map icon
                  <select value={t.icon_size} onchange={(e) => set(i, { icon_size: +e.currentTarget.value })}>
                    <option value={-1}>None</option><option value={0}>Large</option><option value={1}>Medium</option><option value={2}>Small</option>
                  </select>
                  {#if t.icon_size >= 0}
                    <select value={t.icon_color} aria-label="Icon colour" onchange={(e) => set(i, { icon_color: e.currentTarget.value })}>{#each info?.colors ?? [] as c (c)}<option value={c}>{c}</option>{/each}</select>
                    {#if !section}<select value={t.icon_shape} aria-label="Icon shape" title="Used by categories without a shape of their own" onchange={(e) => set(i, { icon_shape: e.currentTarget.value })}>{#each info?.shapes ?? [] as c (c)}<option value={c}>{c}</option>{/each}</select>{:else}<span class="muted">shape: {shapeOf(t)}</span>{/if}
                  {/if}
                </label>
              </div>

              <div class="items">
                <div class="muted">{items.length} item{items.length === 1 ? '' : 's'} in this tier right now</div>
                <div class="list">
                  {#each showAll[i] ? items : items.slice(0, 18) as e (e.kind + e.base + e.name + e.level)}
                    <span class="chip" title={e.gamble ? `${e.category}. A gamble: a cheaper unique shares this base, so it gets an orange label` : e.category}>{entryLabel(e)}{#if e.gamble}{' '}<span class="muted">or cheaper</span>{/if} <b class="gold">{inUnit(e.ex, t.unit)}</b></span>
                  {/each}
                  {#if items.length > 18}<button class="ghost sm" onclick={() => (showAll[i] = !showAll[i])}>{showAll[i] ? 'Show less' : `Show all ${items.length}`}</button>{/if}
                </div>
              </div>
            </div>
          </div>
        {:else}
          <p class="muted">No tiers here yet. Add one to start.</p>
        {/each}
      {/if}
    </div>
  </div>
</div>

<style>

  .lead { max-width: 900px; }
  .groups { display: flex; flex-wrap: wrap; gap: 4px 14px; align-items: center; }
  .nowrap { white-space: nowrap; gap: 6px; }
  .search { width: 100%; }
  .profiles button.on { background: #2a1f12; border-color: var(--gold); color: var(--gold2); }
  .pname { font-weight: 600; width: 200px; }
  .taken { opacity: 0.55; }
  .levels label { display: flex; align-items: center; gap: 6px; padding: 5px 10px; border: 1px solid var(--line2); border-radius: 6px; cursor: pointer; }
  .levels label.on { background: #2a1f12; border-color: var(--gold); color: var(--gold2); }
  .levels label:focus-within { outline: 2px solid var(--gold); outline-offset: 2px; }
  .note { margin: 4px 0 0; padding: 6px 10px; border-left: 3px solid var(--gold); background: #2a1f12; font-size: 12.5px; }
  .themes { display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: var(--space-2); }
  .theme { display: flex; flex-direction: column; align-items: flex-start; gap: 4px; text-align: left; padding: 10px; height: auto; min-height: 0; white-space: normal; }
  .theme .about { font-size: 11.5px; line-height: 1.3; }
  .sw { display: flex; gap: 3px; }
  .sw i { width: 22px; height: 18px; border: 2px solid; font-style: normal; font-size: 11px; display: grid; place-items: center; font-weight: 700; }
  .files { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: var(--space-2) var(--space-3); max-height: 180px; overflow: auto; }
  .file { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .layout { display: grid; grid-template-columns: 210px 1fr; gap: var(--space-4); align-items: start; }
  aside { display: flex; flex-direction: column; padding: 8px; gap: 2px; position: sticky; top: 0; max-height: calc(100vh - 120px); overflow: auto; }
  .glabel { font-size: 11px; text-transform: uppercase; letter-spacing: 0.06em; margin: 10px 6px 2px; }
  .sec { display: flex; justify-content: space-between; align-items: center; gap: 6px; text-align: left; background: none; border: 1px solid transparent; padding: 5px 8px; }
  .sec.on { background: #2a1f12; border-color: var(--line2); }
  .sec.off { opacity: 0.5; }
  .sec .muted { font-size: 11px; }
  .tag { font-size: 10.5px; padding: 0 5px; border: 1px solid var(--line2); border-radius: 4px; }
  .tiers { display: flex; flex-direction: column; gap: var(--space-3); min-width: 0; }
  .tier { display: grid; grid-template-columns: 250px 1fr; gap: 16px; }
  .preview { display: flex; flex-direction: column; gap: 8px; padding: 14px; border-radius: 8px; background: repeating-linear-gradient(45deg, #1b1a17, #1b1a17 8px, #22201b 8px, #22201b 16px); }
  .drop { border: 2px solid; padding: 3px 10px; align-self: flex-start; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-family: 'Fontin', Georgia, serif; }
  .fx { display: flex; flex-direction: column; gap: 4px; font-size: 12px; }
  .range { color: var(--gold2); font-weight: 600; font-size: 13px; }
  .beam { display: inline-block; width: 6px; height: 16px; margin-right: 6px; vertical-align: middle; border-radius: 3px; }
  .edit { display: flex; flex-direction: column; gap: var(--space-3); min-width: 0; }
  /* A narrow tier card wraps its controls instead of pushing them past its edge. */
  .edit select { max-width: 100%; }
  .icon-pick { min-width: 0; max-width: 100%; }
  .name { font-weight: 600; width: 170px; }
  .items .list { display: flex; flex-wrap: wrap; gap: 4px; margin-top: 4px; }
  .button-like { cursor: pointer; border: 1px solid var(--line2); border-radius: 6px; padding: 3px 9px; font-size: 12.5px; }
  input[type='color'] { width: 32px; height: 24px; padding: 0; border: none; background: none; }
  @media (max-width: 1000px) { .tier { grid-template-columns: 1fr; } .layout { grid-template-columns: 1fr; } aside { position: static; max-height: 240px; } }
</style>
