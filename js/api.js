export const MODULES = ['calisthenics', 'languages', 'coding', 'cyber', 'habits', 'wallet', 'rubiks'];
export const isDemo = location.hostname.endsWith('github.io');

async function remoteGet(m) {
  const r = await fetch(`/api/state/${m}`);
  if (r.status === 401) { location.href = '/login'; throw new Error('auth'); }
  if (!r.ok) throw new Error(`GET ${m} ${r.status}`);
  return r.json();
}

async function remotePut(m, data, keepalive) {
  const r = await fetch(`/api/state/${m}`, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(data),
    keepalive: !!keepalive
  });
  if (r.status === 401) { location.href = '/login'; throw new Error('auth'); }
  if (!r.ok) throw new Error(`PUT ${m} ${r.status}`);
}

async function demoGet(m) {
  const k = 'wojtech_demo_' + m;
  const s = localStorage.getItem(k);
  if (s) return JSON.parse(s);
  try {
    const r = await fetch(`seed/${m}.json`);
    if (r.ok) {
      const d = await r.json();
      localStorage.setItem(k, JSON.stringify(d));
      return d;
    }
  } catch (e) {}
  return {};
}

async function demoPut(m, data) {
  localStorage.setItem('wojtech_demo_' + m, JSON.stringify(data));
}

export const getModule = (m) => (isDemo ? demoGet(m) : remoteGet(m));
export const putModule = (m, d, keepalive) => (isDemo ? demoPut(m, d) : remotePut(m, d, keepalive));
