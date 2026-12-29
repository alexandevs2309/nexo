const nEl = document.getElementById('n');
const estado = document.getElementById('estado');
async function refrescar() {
  const r = await fetch('/api/contador');
  const d = await r.json();
  nEl.textContent = d.n;
}
document.getElementById('inc').addEventListener('click', async () => {
  estado.textContent = '...';
  const r = await fetch('/api/inc', { method: 'POST' });
  const d = await r.json();
  nEl.textContent = d.n;
  estado.textContent = 'OK';
});
refrescar().catch(e => estado.textContent = String(e));
