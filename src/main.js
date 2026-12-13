'use strict';
/* ───────── i18n ───────── */
const I18N = {
  ru: {
    th_mono: 'Тёмная', th_light: 'Светлая',
    sync: 'Синхронизация', new_goal: 'Новая цель', saved_so_far: 'Накоплено',
    of_target: 'из {t} · активных целей: {n}', forecast_title: 'Когда накоплю?',
    monthly_label: 'Откладываю в месяц, ₽', monthly_ph: 'Авто — по вашей истории', calc: 'Рассчитать',
    st_left: 'Осталось', st_pace: 'Темп в месяц', st_time: 'Срок', auto: 'авто',
    cached_rates: 'курс из кэша', refresh_rates: 'Обновить курсы', goals: 'Цели',
    empty_t: 'Пока пусто', empty_d: 'Добавьте первую цель — достаточно названия, цены или ссылки на товар.',
    deposit: 'Пополнить', withdraw: 'Снять', saved: 'Накоплено', left: 'Осталось', reached: 'Достигнута',
    refresh_price: 'Обновить цену с сайта', add_link: 'Указать ссылку на товар', price_link: 'Цена и ссылка', del: 'Удалить цель',
    name_l: 'Название', name_ph: 'Например, MacBook', price_l: 'Цена', url_l: 'Ссылка на товар',
    add_hint: 'Введите цену, ссылку или оба поля. Если указана только ссылка, цену найдём на сайте сами.',
    add_btn: 'Добавить цель', cancel: 'Отмена',
    dep_title: 'Пополнить «{n}»', wd_title: 'Снять с «{n}»', amount: 'Сумма', have: 'Сейчас на цели: {s}',
    price_title: 'Цена и ссылка', manual: 'Задать цену вручную', save_price: 'Сохранить', from_site: 'Взять цену с сайта', fetch_btn: 'Найти цену',
    del_title: 'Удалить цель?', del_text: '«{n}» и вся история пополнений будут удалены. Это нельзя отменить.', del_btn: 'Удалить',
    sync_title: 'Облачная синхронизация', sync_hint: 'Один и тот же код комнаты на всех устройствах — одни и те же цели.',
    room: 'Код комнаты', push: 'Выгрузить', pull: 'Загрузить', pull_warn: 'Загрузка заменит данные на этом устройстве.',
    t_added: 'Цель добавлена', t_dep: 'Пополнено', t_wd: 'Снято', t_price: 'Цена обновлена', t_del: 'Цель удалена',
    t_push: 'Выгружено в облако', t_pull: 'Данные загружены', t_rates: 'Курсы обновлены',
    e_name: 'Введите название цели', e_price: 'Цена должна быть больше нуля', e_url: 'Ссылка выглядит неверно',
    e_amount: 'Введите сумму больше нуля', e_monthly: 'Сумма в месяц должна быть больше нуля', e_sync: 'Заполните все поля синхронизации',
    e_tauri: 'Не найден Tauri API', y: 'г', mo: 'мес', over10: 'Больше 10 лет', all_set: 'Всё накоплено', no_pace: 'Нужны пополнения',
  },
  en: {
    th_indigo: 'Indigo', th_mono: 'Mono', th_light: 'Light',
    sync: 'Sync', new_goal: 'New goal', saved_so_far: 'Saved so far',
    of_target: 'of {t} · {n} active goals', forecast_title: 'When will I get there?',
    monthly_label: 'Saving per month, ₽', monthly_ph: 'Auto — from your history', calc: 'Calculate',
    st_left: 'Left to save', st_pace: 'Monthly pace', st_time: 'Time to go', auto: 'auto',
    cached_rates: 'cached rates', refresh_rates: 'Refresh rates', goals: 'Goals',
    empty_t: 'Nothing here yet', empty_d: 'Add your first goal — a name plus a price or a product link is enough.',
    deposit: 'Add money', withdraw: 'Take out', saved: 'Saved', left: 'Left', reached: 'Reached',
    refresh_price: 'Update price from site', add_link: 'Add product link', price_link: 'Price & link', del: 'Delete goal',
    name_l: 'Name', name_ph: 'e.g. MacBook', price_l: 'Price', url_l: 'Product link',
    add_hint: 'Enter a price, a link, or both. With only a link, we’ll find the price on the site.',
    add_btn: 'Add goal', cancel: 'Cancel',
    dep_title: 'Add money to “{n}”', wd_title: 'Take out of “{n}”', amount: 'Amount', have: 'Currently saved: {s}',
    price_title: 'Price & link', manual: 'Set price manually', save_price: 'Save', from_site: 'Get price from site', fetch_btn: 'Fetch price',
    del_title: 'Delete this goal?', del_text: '“{n}” and its deposit history will be removed. This can’t be undone.', del_btn: 'Delete',
    sync_title: 'Cloud sync', sync_hint: 'Use the same room code on every device to share your goals.',
    room: 'Room code', push: 'Upload', pull: 'Download', pull_warn: 'Downloading replaces the data on this device.',
    t_added: 'Goal added', t_dep: 'Money added', t_wd: 'Money taken out', t_price: 'Price updated', t_del: 'Goal deleted',
    t_push: 'Uploaded to cloud', t_pull: 'Data downloaded', t_rates: 'Rates refreshed',
    e_name: 'Enter a goal name', e_price: 'Price must be greater than zero', e_url: 'That link doesn’t look right',
    e_amount: 'Enter an amount greater than zero', e_monthly: 'Monthly amount must be greater than zero', e_sync: 'Fill in all sync fields',
    e_tauri: 'Tauri API not found', y: 'y', mo: 'mo', over10: 'Over 10 years', all_set: 'All set', no_pace: 'Add a deposit',
  },
};
/* ───────── helpers ───────── */
const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => [...r.querySelectorAll(s)];
const store = {
  get: (k, d) => { try { return localStorage.getItem(k) ?? d; } catch { return d; } },
  set: (k, v) => { try { localStorage.setItem(k, v); } catch { } },
};
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const ICON = n => `<svg class="ic"><use href="#i-${n}"/></svg>`;
let lang = store.get('stash.lang', (navigator.language || '').startsWith('ru') ? 'ru' : 'en');
let theme = store.get('stash.theme', 'mono');
function applyTheme() {
  document.documentElement.setAttribute('data-theme', theme);
  $$('[data-theme]').forEach(b => b.classList.toggle('on', b.dataset.theme === theme));
}
const t = (k, v = {}) => (I18N[lang][k] ?? k).replace(/\{(\w+)\}/g, (_, x) => v[x] ?? '');
const nf = () => new Intl.NumberFormat(lang === 'ru' ? 'ru-RU' : 'en-US', { maximumFractionDigits: 0 });
const rub = n => nf().format(Math.round(n || 0)) + ' ₽';
const webFallback = (() => {
  const KEY = 'stash.web.data';
  const load = () => {
    try { return JSON.parse(localStorage.getItem(KEY)) || { goals: [], last_rates: [82.0, 90.0], rates_updated_at: 0, cashflow_log: [] }; }
    catch { return { goals: [], last_rates: [82.0, 90.0], rates_updated_at: 0, cashflow_log: [] }; }
  };
  const save = d => { try { localStorage.setItem(KEY, JSON.stringify(d)); } catch { } };
  const toRub = (a, c, r) => c === 'USD' ? a * r[0] : c === 'EUR' ? a * r[1] : a;
  const savedOf = (g, r) => (g.saved_rub || 0) + (g.saved_usd || 0) * r[0] + (g.saved_eur || 0) * r[1];
  const syncStatus = (g, r) => { g.status = (g.price_rub - savedOf(g, r)) <= 0.5 ? 'Completed' : 'Active'; };

  return async (cmd, args = {}) => {
    const d = load(), r = d.last_rates || [82.0, 90.0];
    if (cmd === 'get_goals') return d.goals;
    if (cmd === 'get_status_summary') {
      let target = 0, saved = 0, active = 0;
      for (const g of d.goals) {
        if (g.status === 'Active') active++;
        target += g.price_rub;
        saved += Math.min(g.price_rub, savedOf(g, r));
      }
      return { total_goals: d.goals.length, active_goals: active, total_target_rub: target, total_saved_rub: saved, overall_percent: target > 0 ? (saved / target) * 100 : 0, usd_rate: r[0], eur_rate: r[1] };
    }
    if (cmd === 'add_goal') {
      if (!args.priceRub) throw 'На iPhone укажите цену вручную (парсер сайтов работает в версии для ПК)';
      const price = toRub(args.priceRub, args.currency || 'RUB', r);
      d.goals.push({ id: crypto.randomUUID(), name: args.name, price_rub: price, url: args.url || null, saved_rub: 0, saved_eur: 0, saved_usd: 0, status: 'Active' });
      save(d); return 'OK';
    }
    if (cmd === 'deposit_goal') {
      const g = d.goals.find(x => x.id === args.id); if (!g) throw 'Цель не найдена';
      if (args.currency === 'USD') g.saved_usd += args.amount;
      else if (args.currency === 'EUR') g.saved_eur += args.amount;
      else g.saved_rub += args.amount;
      syncStatus(g, r);
      d.cashflow_log.push({ amount_rub: toRub(args.amount, args.currency, r), timestamp_secs: Math.floor(Date.now() / 1000) });
      save(d); return 'OK';
    }
    if (cmd === 'withdraw_goal') {
      const g = d.goals.find(x => x.id === args.id); if (!g) throw 'Цель не найдена';
      const total = savedOf(g, r), need = toRub(args.amount, args.currency, r);
      if (need - total > 0.5) throw `Недостаточно средств (доступно ${Math.round(total)} ₽)`;
      if (Math.abs(need - total) <= 0.5) { g.saved_rub = g.saved_usd = g.saved_eur = 0; }
      else {
        let left = need;
        const tR = Math.min(g.saved_rub, left); g.saved_rub -= tR; left -= tR;
        if (left > 0 && r[0] > 0) { const tU = Math.min(g.saved_usd, left / r[0]); g.saved_usd -= tU; left -= tU * r[0]; }
        if (left > 0 && r[1] > 0) { const tE = Math.min(g.saved_eur, left / r[1]); g.saved_eur -= tE; }
      }
      syncStatus(g, r);
      d.cashflow_log.push({ amount_rub: -need, timestamp_secs: Math.floor(Date.now() / 1000) });
      save(d); return 'OK';
    }
    if (cmd === 'update_goal_price') {
      const g = d.goals.find(x => x.id === args.id); if (!g) throw 'Цель не найдена';
      g.price_rub = args.newPriceRub; syncStatus(g, r); save(d); return 'OK';
    }
    if (cmd === 'refresh_goal_price_by_url') throw 'Автопарсинг по ссылке доступен в версии для Windows';
    if (cmd === 'delete_goal') {
      d.goals = d.goals.filter(x => x.id !== args.id);
      if (!d.goals.length) d.cashflow_log = [];
      save(d); return 'OK';
    }
    if (cmd === 'calculate_goal') {
      let cached = false;
      if (args.forceRefresh || Date.now() / 1000 - (d.rates_updated_at || 0) > 7200) {
        try {
          const res = await fetch('https://www.cbr-xml-daily.ru/daily_json.js').then(x => x.json());
          d.last_rates = [res.Valute.USD.Value, res.Valute.EUR.Value];
          d.rates_updated_at = Math.floor(Date.now() / 1000);
          d.goals.forEach(g => syncStatus(g, d.last_rates));
          save(d);
        } catch { cached = true; }
      }
      const nr = d.last_rates;
      let rem = 0, sav = 0;
      for (const g of d.goals) { const l = Math.max(0, g.price_rub - savedOf(g, nr)); rem += l; sav += g.price_rub - l; }
      let pace = args.monthly > 0 ? args.monthly : 0, auto = false;
      if (!pace) {
        auto = true;
        const net = d.cashflow_log.reduce((s, e) => s + e.amount_rub, 0);
        if (net > 0) {
          const first = Math.min(...d.cashflow_log.map(e => e.timestamp_secs));
          const mos = Math.max(1, (Date.now() / 1000 - first) / (30 * 86400));
          pace = net / mos;
        } else pace = sav;
      }
      const months = pace > 0 ? Math.ceil(rem / pace) : 0;
      return { total_goals: d.goals.length, remaining_rub: rem, effective_monthly_rub: pace, is_auto_pace: auto, months_needed: months, is_over_ten_years: months > 120, usd_rate: nr[0], eur_rate: nr[1], is_cached_rates: cached };
    }
    if (cmd === 'sync_cloud_push') {
      const res = await fetch(`${args.supabaseUrl.replace(/\/$/, '')}/rest/v1/stash_rooms?on_conflict=room_code`, {
        method: 'POST',
        headers: { apikey: args.supabaseKey, Authorization: `Bearer ${args.supabaseKey}`, 'Content-Type': 'application/json', Prefer: 'resolution=merge-duplicates' },
        body: JSON.stringify({ room_code: args.roomCode, payload: d })
      });
      if (!res.ok) throw `Ошибка Supabase: ${res.status}`;
      return 'OK';
    }
    if (cmd === 'sync_cloud_pull') {
      const res = await fetch(`${args.supabaseUrl.replace(/\/$/, '')}/rest/v1/stash_rooms?room_code=eq.${encodeURIComponent(args.roomCode)}&select=room_code,payload`, {
        headers: { apikey: args.supabaseKey, Authorization: `Bearer ${args.supabaseKey}` }
      });
      if (!res.ok) throw `Ошибка Supabase: ${res.status}`;
      const rows = await res.json();
      if (!rows.length) throw 'Комната не найдена';
      save(rows[0].payload); return 'OK';
    }
  };
})();

const invoke = (cmd, args) => {
  const fn = window.__TAURI__?.core?.invoke;
  return fn ? fn(cmd, args) : webFallback(cmd, args);
};

/* Parses "12 500,50" → 12500.5; returns null for empty, NaN for garbage */
const num = v => {
  const s = String(v ?? '').trim().replace(/\s/g, '').replace(',', '.');
  return s === '' ? null : Number(s);
};
const okNum = n => Number.isFinite(n) && n > 0;
const normUrl = v => {
  v = (v || '').trim();
  if (!v) return null;
  if (!/^https?:\/\//i.test(v)) v = 'https://' + v;
  try { const u = new URL(v); return u.hostname.includes('.') ? u.href : undefined; } catch { return undefined; }
};
const host = u => { try { return new URL(u).hostname.replace(/^www\./, ''); } catch { return u; } };
/* ───────── toasts ───────── */
function toast(msg, type = 'ok') {
  const el = document.createElement('div');
  el.className = `toast ${type}`;
  el.innerHTML = ICON(type === 'ok' ? 'check' : 'x') + `<span>${esc(msg)}</span>`;
  $('#toasts').append(el);
  setTimeout(() => { el.classList.add('out'); setTimeout(() => el.remove(), 320); }, 3200);
}
const fail = e => toast(typeof e === 'string' ? e : (e?.message || JSON.stringify(e)), 'err');
/* Runs fn while the button shows a spinner and is disabled */
async function busy(btn, fn) {
  if (btn.disabled) return;
  btn.disabled = true; btn.classList.add('loading');
  try { return await fn(); } catch (e) { fail(e); } finally { btn.disabled = false; btn.classList.remove('loading'); }
}
/* ───────── state ───────── */
let goals = [], sum = null, calc = null;
const seen = new Map();            // id → last progress (for smooth re-fill)
let heroPrev = 0;
const rates = () => ({ usd: sum?.usd_rate || 0, eur: sum?.eur_rate || 0 });
/* Total saved for a goal in RUB. If your backend already returns saved_rub as the
   full ruble equivalent, change this to `return g.saved_rub`. */
const savedRub = g => { const r = rates(); return (g.saved_rub || 0) + (g.saved_usd || 0) * r.usd + (g.saved_eur || 0) * r.eur; };
const approx = v => {
  const r = rates(); if (!r.usd || !r.eur) return '';
  const f = new Intl.NumberFormat(lang === 'ru' ? 'ru-RU' : 'en-US', { maximumFractionDigits: 0 });
  return `≈ $${f.format(Math.round(v / r.usd))} • €${f.format(Math.round(v / r.eur))}`;
};
/* ───────── render ───────── */
function applyLang() {
  document.documentElement.lang = lang;
  $$('[data-i18n]').forEach(e => e.textContent = t(e.dataset.i18n));
  $$('[data-i18n-ph]').forEach(e => e.placeholder = t(e.dataset.i18nPh));
  $$('[data-lang]').forEach(b => b.classList.toggle('on', b.dataset.lang === lang));
  render(); renderCalc();
}
function countUp(el, from, to) {
  const t0 = performance.now(), d = 900;
  const step = now => {
    const k = Math.min(1, (now - t0) / d), e = 1 - Math.pow(1 - k, 3);
    el.textContent = rub(from + (to - from) * e);
    if (k < 1) requestAnimationFrame(step);
  };
  requestAnimationFrame(step);
}
function render() {
  if (!sum) return;
  const total = sum.total_saved_rub || 0;
  countUp($('#heroTotal'), heroPrev, total); heroPrev = total;
  $('#heroSub').textContent = t('of_target', { t: rub(sum.total_target_rub), n: sum.active_goals });
  const pct = Math.max(0, Math.min(100, sum.overall_percent || 0));
  $('#heroPct').textContent = `${Math.round(pct)}%`;
  requestAnimationFrame(() => $('#heroBar').style.setProperty('--p', pct / 100));
  const r = rates();
  $('#heroRates').textContent = r.usd ? `$1 = ${r.usd.toFixed(1)} ₽ • €1 = ${r.eur.toFixed(1)} ₽` : '';
  $('#empty').hidden = goals.length > 0;
  const grid = $('#grid'), fresh = [];
  let n = 0;
  grid.innerHTML = goals.map(g => {
    const s = savedRub(g), p = g.price_rub > 0 ? Math.min(1, s / g.price_rub) : 0;
    const done = g.status === 'Completed' || p >= 1, isNew = !seen.has(g.id);
    const left = Math.max(0, g.price_rub - s);
    fresh.push([g.id, p]);
    return `<article class="card ${done ? 'done' : ''} ${isNew ? 'enter' : ''}" style="--i:${isNew ? n++ : 0}" data-id="${esc(g.id)}">
      <div class="ch">
        <h3>${esc(g.name)}${done ? `<span class="badge">${ICON('check')}${t('reached')}</span>` : ''}</h3>
        <div class="menu">
          <button class="icon" data-act="menu" aria-label="Menu">${ICON('more')}</button>
          <div class="menu-list">
            <button data-act="price">${ICON('edit')}${t('price_link')}</button>
            <hr>
            <button class="del" data-act="delete">${ICON('trash')}${t('del')}</button>
          </div>
        </div>
      </div>
      <div class="price"><b>${rub(g.price_rub)}</b><span class="approx">${approx(g.price_rub)}</span>
        <button class="icon pr-act" data-act="${g.url ? 'refresh' : 'price'}" aria-label="${g.url ? t('refresh_price') : t('add_link')}" title="${g.url ? t('refresh_price') : t('add_link')}">${ICON(g.url ? 'refresh' : 'link')}</button>
      </div>
      ${g.url ? `<span class="src">${ICON('link').replace('class="ic"', 'class="ic sm"')}${esc(host(g.url))}</span>` : ''}
      <div class="bar"><i data-p="${p}" style="--p:${seen.get(g.id) ?? 0}"></i></div>
      <div class="meta">
        <div>${t('saved')}<br><b>${rub(s)}</b></div>
        <div>${t('left')}<br><b>${rub(left)}</b>${left ? `<br><span class="approx">${approx(left)}</span>` : ''}</div>
      </div>
      <div class="cf">
        <button class="btn primary" data-act="deposit">${ICON('plus')}${t('deposit')}</button>
        <button class="btn soft" data-act="withdraw">${ICON('minus')}${t('withdraw')}</button>
      </div>
    </article>`;
  }).join('');
  requestAnimationFrame(() => requestAnimationFrame(() => {
    $$('.bar i[data-p]', grid).forEach(i => i.style.setProperty('--p', i.dataset.p));
  }));
  fresh.forEach(([id, p]) => seen.set(id, p));
}
function renderCalc() {
  const c = calc, out = $('#calcOut');
  if (!c) { out.innerHTML = ''; return; }
  $('#calcCached').hidden = !c.is_cached_rates;
  let time;
  if (c.remaining_rub <= 0) time = t('all_set');
  else if (c.is_over_ten_years) time = t('over10');
  else if (!c.effective_monthly_rub || c.months_needed == null) time = t('no_pace');
  else {
    const m = Math.ceil(c.months_needed), y = Math.floor(m / 12), mo = m % 12;
    const d = new Date(); d.setMonth(d.getMonth() + m);
    const when = d.toLocaleDateString(lang === 'ru' ? 'ru-RU' : 'en-US', { month: 'short', year: 'numeric' });
    time = `${y ? `${y} ${t('y')} ` : ''}${mo || !y ? `${mo} ${t('mo')}` : ''}`.trim() + ` · ${when}`;
  }
  out.innerHTML = `
    <div class="stat"><small>${t('st_left')}</small><b>${rub(c.remaining_rub)}</b></div>
    <div class="stat"><small>${t('st_pace')}</small><b>${rub(c.effective_monthly_rub)}${c.is_auto_pace ? `<em>${t('auto')}</em>` : ''}</b></div>
    <div class="stat"><small>${t('st_time')}</small><b>${esc(time)}</b></div>`;
}
/* ───────── data ───────── */
async function refresh() {
  [goals, sum] = await Promise.all([invoke('get_goals'), invoke('get_status_summary')]);
  render();
  await runCalc(false).catch(() => { });
  sum = await invoke('get_status_summary');
  render();
}

async function runCalc(force, validate = false) {
  const raw = num($('#monthly').value);
  if (raw !== null && !okNum(raw)) { if (validate) toast(t('e_monthly'), 'err'); return; }
  calc = await invoke('calculate_goal', { monthly: raw, forceRefresh: force ? true : null });
  renderCalc();
}
/* ───────── dialogs ───────── */
let ctx = { id: null, mode: 'deposit', cur: 'RUB', addCur: 'RUB' };
const goal = id => goals.find(g => g.id === id);
const openDlg = d => { closeMenus(); d.showModal(); };
const closeDlg = d => d.close();
document.addEventListener('click', e => {
  const d = e.target.closest('dialog');
  if (e.target.tagName === 'DIALOG') {                               // backdrop click only
    const r = e.target.getBoundingClientRect();
    if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom) e.target.close();
  }
  else if (e.target.closest('[data-close]')) d?.close();
  const o = e.target.closest('[data-open]'); if (o?.dataset.open === 'add') openAdd();
  if (!e.target.closest('.menu')) closeMenus();
});
function closeMenus() { $$('.menu.open').forEach(m => m.classList.remove('open')); }
function openAdd() {
  $('#addForm').reset();
  ctx.addCur = 'RUB';
  $$('#addCurSeg button').forEach(b => b.classList.toggle('on', b.dataset.addCur === 'RUB'));
  openDlg($('#dlgAdd'));
  setTimeout(() => $('#addName').focus({ preventScroll: true }), 80);
}
function openMoney(id, mode) {
  const g = goal(id); if (!g) return;
  ctx = { id, mode, cur: 'RUB' };
  $('#moneyTitle').textContent = t(mode === 'deposit' ? 'dep_title' : 'wd_title', { n: g.name });
  $('#moneyLbl').textContent = t(mode);
  $('#moneyAmount').value = '';
  $$('#curSeg button').forEach(b => b.classList.toggle('on', b.dataset.cur === 'RUB'));
  const parts = [[g.saved_rub, rub(g.saved_rub)], [g.saved_usd, `$${nf().format(g.saved_usd)}`], [g.saved_eur, `€${nf().format(g.saved_eur)}`]].filter(p => p[0] > 0).map(p => p[1]);
  $('#moneyHave').textContent = t('have', { s: parts.join(' • ') || rub(0) });
  openDlg($('#dlgMoney'));
  setTimeout(() => $('#moneyAmount').focus({ preventScroll: true }), 80);
}
function openPrice(id) {
  const g = goal(id); if (!g) return;
  ctx.id = id;
  $('#priceVal').value = g.price_rub || '';
  $('#priceUrl').value = g.url || '';
  openDlg($('#dlgPrice'));
}
/* ───────── events ───────── */
$('#grid').addEventListener('click', e => {
  const b = e.target.closest('[data-act]'); if (!b) return;
  const id = b.closest('.card').dataset.id, act = b.dataset.act;
  if (act === 'menu') { const m = b.closest('.menu'), was = m.classList.contains('open'); closeMenus(); m.classList.toggle('open', !was); e.stopPropagation(); }
  else if (act === 'deposit' || act === 'withdraw') openMoney(id, act);
  else if (act === 'price') openPrice(id);
  else if (act === 'delete') { ctx.id = id; $('#delText').textContent = t('del_text', { n: goal(id).name }); openDlg($('#dlgDelete')); }
  else if (act === 'refresh') busy(b, async () => {            // 1-click: backend reuses saved url
    await invoke('refresh_goal_price_by_url', { id, url: null }); toast(t('t_price')); await refresh();
  });
});
$('#openAdd').onclick = openAdd;
$('#openSync').onclick = () => openDlg($('#dlgSync'));
$$('[data-lang]').forEach(b => b.onclick = () => { lang = b.dataset.lang; store.set('stash.lang', lang); applyLang(); });
$$('[data-theme]').forEach(b => b.onclick = () => { theme = b.dataset.theme; store.set('stash.theme', theme); applyTheme(); });
$$('#addCurSeg button').forEach(b => b.onclick = () => { ctx.addCur = b.dataset.addCur; $$('#addCurSeg button').forEach(x => x.classList.toggle('on', x === b)); });

$$('#curSeg button').forEach(b => b.onclick = () => { ctx.cur = b.dataset.cur; $$('#curSeg button').forEach(x => x.classList.toggle('on', x === b)); });
$('#addForm').onsubmit = e => {
  e.preventDefault();
  const name = $('#addName').value.trim(), p = num($('#addPrice').value), rawUrl = $('#addUrl').value.trim(), url = normUrl(rawUrl);
  if (!name) return toast(t('e_name'), 'err');
  if (p !== null && !okNum(p)) return toast(t('e_price'), 'err');
  if (rawUrl && url === undefined) return toast(t('e_url'), 'err');
  busy($('#addBtn'), async () => {
    await invoke('add_goal', { name, priceRub: p, currency: ctx.addCur, url: url || null });
    closeDlg($('#dlgAdd')); toast(t('t_added')); await refresh();
  });
};
$('#moneyForm').onsubmit = e => {
  e.preventDefault();
  const amount = num($('#moneyAmount').value);
  if (!okNum(amount)) return toast(t('e_amount'), 'err');
  const { id, mode, cur } = ctx;
  busy($('#moneyBtn'), async () => {
    await invoke(mode === 'deposit' ? 'deposit_goal' : 'withdraw_goal', { id, amount, currency: cur });
    closeDlg($('#dlgMoney')); toast(t(mode === 'deposit' ? 't_dep' : 't_wd')); await refresh();
  });
};
$('#priceForm').onsubmit = e => {
  e.preventDefault();
  const p = num($('#priceVal').value);
  if (!okNum(p)) return toast(t('e_price'), 'err');
  busy($('#priceBtn'), async () => {
    await invoke('update_goal_price', { id: ctx.id, newPriceRub: p });
    closeDlg($('#dlgPrice')); toast(t('t_price')); await refresh();
  });
};
$('#urlForm').onsubmit = e => {
  e.preventDefault();
  const g = goal(ctx.id), raw = $('#priceUrl').value.trim(), url = normUrl(raw);
  if (raw && url === undefined) return toast(t('e_url'), 'err');
  if (!url && !g.url) return toast(t('e_url'), 'err');
  const send = !url || url === g.url ? null : url;                // unchanged link → null (backend uses saved one)
  busy($('#urlBtn'), async () => {
    await invoke('refresh_goal_price_by_url', { id: ctx.id, url: send });
    closeDlg($('#dlgPrice')); toast(t('t_price')); await refresh();
  });
};
$('#delBtn').onclick = e => busy(e.currentTarget, async () => {
  await invoke('delete_goal', { id: ctx.id });
  seen.delete(ctx.id); closeDlg($('#dlgDelete')); toast(t('t_del')); await refresh();
});
$('#calcForm').onsubmit = e => { e.preventDefault(); busy($('#calcBtn'), () => runCalc(false, true)); };
$('#refreshRates').onclick = e => busy(e.currentTarget, async () => { await runCalc(true, true); sum = await invoke('get_status_summary'); render(); toast(t('t_rates')); });
/* ───────── cloud sync ───────── */
const SYNC = { sbUrl: 'stash.sbUrl', sbKey: 'stash.sbKey', sbRoom: 'stash.sbRoom' };
Object.entries(SYNC).forEach(([id, k]) => {
  const el = $('#' + id); el.value = store.get(k, '');
  el.addEventListener('input', () => store.set(k, el.value.trim()));
});
function syncArgs() {
  const supabaseUrl = $('#sbUrl').value.trim(), supabaseKey = $('#sbKey').value.trim(), roomCode = $('#sbRoom').value.trim();
  if (!supabaseUrl || !supabaseKey || !roomCode) { toast(t('e_sync'), 'err'); return null; }
  if (normUrl(supabaseUrl) === undefined) { toast(t('e_url'), 'err'); return null; }
  return { supabaseUrl, supabaseKey, roomCode };
}
$('#pushBtn').onclick = e => { const a = syncArgs(); if (a) busy(e.currentTarget, async () => { await invoke('sync_cloud_push', a); toast(t('t_push')); }); };
$('#pullBtn').onclick = e => { const a = syncArgs(); if (a) busy(e.currentTarget, async () => { await invoke('sync_cloud_pull', a); seen.clear(); await refresh(); toast(t('t_pull')); }); };
/* ───────── boot ───────── */
applyTheme();
applyLang();
refresh().catch(fail);