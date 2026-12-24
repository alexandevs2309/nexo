async function getJson(url) {
  const r = await fetch(url);
  return await r.json();
}
async function postJson(url, data) {
  const r = await fetch(url, {method:'POST', headers:{'Content-Type':'application/json'}, body: JSON.stringify(data)});
  return await r.json();
}
function money(n){ return '$' + Number(n).toFixed(2); }

async function loadDashboard() {
  const d = await getJson('/api/dashboard');
  document.getElementById('inst').textContent = d.institution + ' · Período ' + d.period + ' · Fuente: API Basilisco';
  document.getElementById('kpiStudents').textContent = d.total_students;
  document.getElementById('kpiIncome').textContent = money(d.income);
  document.getElementById('kpiPending').textContent = money(d.pending);
  document.getElementById('kpiAttendance').textContent = d.attendance_rate + '%';
}

async function loadStudents() {
  const rows = await getJson('/api/students');
  const el = document.getElementById('studentsBody');
  el.innerHTML = rows.map(s => `<tr><td>${s.code}</td><td>${s.name}</td><td>${s.grade}</td><td>${s.status}</td><td>${money(s.debt)}</td></tr>`).join('') || '<tr><td colspan="5" class="muted">Sin estudiantes</td></tr>';
}

async function loadPayments() {
  const rows = await getJson('/api/payments');
  const el = document.getElementById('paymentsBody');
  el.innerHTML = rows.slice().reverse().map(p => `<tr><td>${p.student_name}</td><td>${p.concept}</td><td>${money(p.amount)}</td><td>${p.status}</td></tr>`).join('') || '<tr><td colspan="4" class="muted">Sin pagos</td></tr>';
}

document.getElementById('studentForm').addEventListener('submit', async (e) => {
  e.preventDefault();
  const fd = new FormData(e.target);
  const data = {name: fd.get('name'), grade: fd.get('grade'), guardian: fd.get('guardian'), phone: fd.get('phone')};
  const res = await postJson('/api/students', data);
  document.getElementById('studentMsg').textContent = res && res.id ? ('Estudiante registrado: ' + res.code) : 'Error al registrar';
  e.target.reset();
  await loadStudents(); await loadDashboard();
});

document.getElementById('paymentForm').addEventListener('submit', async (e) => {
  e.preventDefault();
  const fd = new FormData(e.target);
  const data = {student_id: Number(fd.get('student_id')), student_name: fd.get('student_name'), concept: fd.get('concept'), amount: Number(fd.get('amount')), status: fd.get('status'), date: fd.get('date')};
  const res = await postJson('/api/payments', data);
  document.getElementById('paymentMsg').textContent = res && res.id ? ('Pago registrado #' + res.id) : 'Error al registrar';
  e.target.reset();
  await loadPayments(); await loadDashboard();
});

document.getElementById('backupBtn').addEventListener('click', async () => {
  const res = await postJson('/api/backup', {});
  document.getElementById('backupOut').textContent = JSON.stringify(res, null, 2);
});

async function boot(){
  await Promise.all([loadDashboard(), loadStudents(), loadPayments()]);
}
boot().catch(err => {
  document.getElementById('inst').textContent = 'Error cargando API: ' + err.message;
});
