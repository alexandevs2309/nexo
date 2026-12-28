const out = document.getElementById('out');
document.getElementById('btn').onclick = async () => {
  const nombre = document.getElementById('nombre').value.trim();
  const r = await fetch('/api/hola?nombre=' + encodeURIComponent(nombre));
  out.textContent = JSON.stringify(await r.json(), null, 2);
};
