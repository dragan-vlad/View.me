import { MODULES, getModule, putModule } from './api.js';
import { DEFAULTS } from './data.js';

export const D = {};
const timers = {};
const dirty = new Set();
const failed = new Set();

export async function load() {
  const res = await Promise.all(MODULES.map(m => getModule(m).catch(e => {
    console.error('[store] load failed:', m, e);
    failed.add(m);
    return {};
  })));
  MODULES.forEach((m, i) => {
    failed.delete(m);
    D[m] = { ...structuredClone(DEFAULTS[m]), ...res[i] };
  });
}

export function save(m) {
  if (!m || failed.has(m)) return;
  dirty.add(m);
  clearTimeout(timers[m]);
  timers[m] = setTimeout(() => flushOne(m), 500);
}

async function flushOne(m) {
  if (!dirty.has(m)) return;
  dirty.delete(m);
  try { await putModule(m, D[m]); }
  catch (e) { dirty.add(m); console.error('[store] save failed:', m, e); }
}

export function flush() {
  dirty.forEach(m => putModule(m, D[m], true).catch(() => {}));
  dirty.clear();
}

export const hasDirty = () => dirty.size > 0;
