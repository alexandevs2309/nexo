const lista = document.getElementById('lista');
const titulo = document.getElementById('titulo');
const estado = document.getElementById('estado');
async function cargar() {
  const r = await fetch('/api/tareas');
  const items = await r.json();
  lista.innerHTML = items.map(t => `<li>#${t.id} - ${t.titulo}</li>`).join('');
}
document.getElementById('agregar').addEventListener('click', async () => {
  const v = titulo.value.trim();
  if (!v) return;
  estado.textContent = '...';
  const r = await fetch('/api/tareas', { method:'POST', headers:{'Content-Type':'application/json'}, body: JSON.stringify({titulo:v}) });
  if (!r.ok) { estado.textContent = 'error'; return; }
  titulo.value = '';
  estado.textContent = 'OK';
  await cargar();
});
cargar().catch(e => estado.textContent = String(e));
