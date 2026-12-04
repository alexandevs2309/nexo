async function getJSON(url, options) {
  const res = await fetch(url, options);
  const text = await res.text();
  let data;
  try { data = JSON.parse(text); } catch { data = text; }
  return { ok: res.ok, status: res.status, data };
}

function show(el, value) {
  const node = typeof el === 'string' ? document.querySelector(el) : el;
  node.textContent = typeof value === 'string' ? value : JSON.stringify(value, null, 2);
}

async function loadHealth() {
  const out = document.querySelector('#health-out');
  out.textContent = 'Consultando...';
  try {
    const r = await getJSON('/api/health');
    out.textContent = `HTTP ${r.status} · status=${r.data.status} · service=${r.data.service}`;
    out.style.color = r.ok ? '#7ee787' : '#ff7b72';
  } catch (e) {
    out.textContent = 'Error: ' + e.message;
    out.style.color = '#ff7b72';
  }
}

async function loadInfo() {
  try {
    const r = await getJSON('/api/info');
    show('#info-out', r.data);
    document.querySelector('#foot-status').textContent = `API OK · requests=${r.data.requests_total ?? '?'} responses=${r.data.responses_total ?? '?'}`;
  } catch (e) {
    show('#info-out', 'Error cargando /api/info: ' + e.message);
    document.querySelector('#foot-status').textContent = 'API no disponible';
  }
}

async function loadProducts() {
  const root = document.querySelector('#products');
  root.innerHTML = '<div class="muted">Cargando...</div>';
  try {
    const r = await getJSON('/api/products');
    const items = Array.isArray(r.data) ? r.data : [];
    root.innerHTML = '';
    items.forEach(p => {
      const el = document.createElement('div');
      el.className = 'product';
      el.innerHTML = `<div><div class="product-name">${p.nombre}</div><div class="product-meta">ID ${p.id} · ${p.categoria} · stock ${p.stock}</div></div><div class="pill">$${p.precio}</div>`;
      el.addEventListener('click', () => loadDetail(p.id));
      root.appendChild(el);
    });
    if (items.length === 0) root.innerHTML = '<div class="muted">Sin productos.</div>';
  } catch (e) {
    root.innerHTML = '<div class="muted">Error: ' + e.message + '</div>';
  }
}

async function loadDetail(id) {
  show('#detail', 'Cargando /api/products/' + id + ' ...');
  try {
    const r = await getJSON('/api/products/' + id);
    show('#detail', { http: r.status, body: r.data });
  } catch (e) {
    show('#detail', 'Error: ' + e.message);
  }
}

async function createProduct() {
  const body = {
    nombre: document.querySelector('#p-name').value,
    precio: Number(document.querySelector('#p-price').value),
    categoria: document.querySelector('#p-cat').value
  };
  show('#post-out', 'Enviando...');
  try {
    const r = await getJSON('/api/products', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body)
    });
    show('#post-out', { http: r.status, body: r.data });
  } catch (e) {
    show('#post-out', 'Error: ' + e.message);
  }
}

async function sendBadJson() {
  show('#post-out', 'Enviando JSON inválido...');
  try {
    const res = await fetch('/api/products', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: '{bad json'
    });
    const text = await res.text();
    let data; try { data = JSON.parse(text); } catch { data = text; }
    show('#post-out', { http: res.status, body: data });
  } catch (e) {
    show('#post-out', 'Error de red/conexión: ' + e.message + ' (puede indicar que el handler falló por JSON inválido)');
  }
}

document.querySelector('#btn-health').addEventListener('click', loadHealth);
document.querySelector('#btn-load').addEventListener('click', loadProducts);
document.querySelector('#btn-refresh').addEventListener('click', loadProducts);
document.querySelector('#btn-create').addEventListener('click', createProduct);
document.querySelector('#btn-bad').addEventListener('click', sendBadJson);

loadInfo();
loadHealth();
loadProducts();
