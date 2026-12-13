const SOURCE = 'https://raw.githubusercontent.com/pampa-stack/shiftanything/main/data/repo.json';
const MAX_BYTES = 16 * 1024 * 1024;
const PAGE_SIZE = 30;
const FILTERS = ['category', 'language', 'license'];
const DAY_MS = 86_400_000;
const REPO = /^https:\/\/github\.com\/[a-z\d-]{1,39}\/[a-z\d._-]{1,100}$/i;
const normalize = text => text.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase();
const text = (value, limit) => typeof value === 'string' && value.trim() && value.length <= limit;

export function indexCatalog(catalog, locale, categories = new Map()) {
  if (catalog?.format !== 1 || !Array.isArray(catalog.entries) || catalog.entries.length > 10_000) {
    throw new Error('Unsupported repository catalog');
  }
  const seen = new Set();
  return catalog.entries.map(entry => {
    const {repo, name, category, language, license, stars, updated, description, audience} = entry;
    const updatedAt = updated === null ? NaN : Date.parse(updated);
    if (!text(repo, 160) || !REPO.test(repo) || /\/\.{1,2}$/.test(repo) || seen.has(repo.toLowerCase())
      || !text(name, 100) || ![category, language, license].every(value => text(value, 80))
      || !Number.isSafeInteger(stars) || stars < 0
      || (updated !== null && (typeof updated !== 'string' || !/^\d{4}-\d{2}-\d{2}$/.test(updated)
        || !Number.isFinite(updatedAt) || new Date(updatedAt).toISOString().slice(0, 10) !== updated))
      || !['it', 'en'].every(key => text(description?.[key], 400) && text(audience?.[key], 240))) {
      throw new Error('Invalid repository entry');
    }
    seen.add(repo.toLowerCase());
    const categoryLabel = categories.get(category) ?? category;
    const search = normalize([name, repo, categoryLabel, language, license, description[locale], audience[locale]].join(' '));
    return {...entry, updatedAt, categoryLabel, search};
  });
}

export function filterRepos(entries, filters, now = Date.now()) {
  const words = normalize(filters.query).trim().split(/\s+/).filter(Boolean);
  const cutoff = Math.floor(now / DAY_MS) * DAY_MS - Number(filters.days) * DAY_MS;
  const minStars = Number(filters.stars);
  return entries.filter(entry => entry.stars >= minStars
    && (!filters.days || entry.updatedAt >= cutoff)
    && FILTERS.every(key => !filters[key] || entry[key] === filters[key])
    && words.every(word => entry.search.includes(word)));
}

async function download() {
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), 20_000);
  try {
    const response = await fetch(SOURCE, {credentials: 'omit', redirect: 'error', signal: controller.signal});
    if (!response.ok || !response.body) throw new Error('Repository catalog unavailable');
    const reader = response.body.getReader();
    const decoder = new TextDecoder('utf-8', {fatal: true});
    let size = 0;
    let json = '';
    for (;;) {
      const {done, value} = await reader.read();
      if (done) return JSON.parse(json + decoder.decode());
      size += value.byteLength;
      if (size > MAX_BYTES) throw new Error('Repository catalog too large');
      json += decoder.decode(value, {stream: true});
    }
  } finally {
    clearTimeout(timeout);
    controller.abort();
  }
}

function mount(panel) {
  const locale = document.documentElement.lang === 'it' ? 'it' : 'en';
  const form = panel.querySelector('form');
  const results = panel.querySelector('[data-repo-results]');
  const status = panel.querySelector('[data-repo-status]');
  const pages = panel.querySelector('[data-repo-pages]');
  const back = panel.querySelector('[data-repo-back]');
  const next = panel.querySelector('[data-repo-next]');
  const retry = panel.querySelector('[data-repo-retry]');
  const labels = panel.dataset;
  const categories = new Map(Object.entries(JSON.parse(labels.categoryLabels)));
  const number = new Intl.NumberFormat(locale);
  const collator = new Intl.Collator(locale);
  const day = new Intl.DateTimeFormat(locale, {dateStyle: 'medium', timeZone: 'UTC'});
  const invoke = window.__TAURI__?.core?.invoke;
  let catalog;
  let shown = [];
  let page = 0;

  function element(tag, value, style) {
    const node = document.createElement(tag);
    if (value) node.textContent = value;
    if (style) node.className = style;
    return node;
  }

  function populateDetails(details, entry) {
    const about = element('p', entry.description[locale]);
    const audience = element('p');
    audience.append(element('strong', labels.audience), ' · ', entry.audience[locale]);
    const metadata = [entry.categoryLabel, entry.language, entry.license, '★ ' + number.format(entry.stars)];
    if (Number.isFinite(entry.updatedAt)) metadata.push(day.format(entry.updatedAt));
    const link = element(invoke ? 'button' : 'a', labels.open, 'btn');
    link.setAttribute('aria-label', labels.open + ' · ' + entry.name);
    if (invoke) {
      link.type = 'button';
      link.addEventListener('click', async () => {
        try {
          await invoke('open_repo_link', {url: entry.repo});
        } catch {
          status.textContent = labels.openError;
        }
      });
    } else {
      link.href = entry.repo;
      link.target = '_blank';
      link.rel = 'noopener noreferrer';
    }
    details.append(about, audience, element('p', metadata.join(' · ')),
      element('p', labels.free + ' · ' + labels.reason), link);
  }

  function card(entry) {
    const row = element('li', '', 'card');
    const details = element('details');
    details.append(element('summary', entry.name, 'c-name'));
    details.addEventListener('toggle', () => {
      if (details.open && details.childElementCount === 1) populateDetails(details, entry);
    });
    row.append(details);
    return row;
  }

  function render() {
    const start = page * PAGE_SIZE;
    const entries = shown.slice(start, start + PAGE_SIZE);
    results.replaceChildren(...entries.map(card));
    pages.hidden = shown.length <= PAGE_SIZE;
    back.disabled = page === 0;
    next.disabled = start + PAGE_SIZE >= shown.length;
    status.textContent = entries.length
      ? labels.count.replace('{first}', number.format(start + 1)).replace('{last}', number.format(start + entries.length))
        .replace('{total}', number.format(shown.length))
      : catalog.length ? labels.noMatches : labels.empty;
  }

  function applyFilters() {
    if (!catalog) return;
    shown = filterRepos(catalog, Object.fromEntries(new FormData(form)));
    page = 0;
    render();
  }

  function turnPage(direction) {
    page += direction;
    render();
    status.focus();
  }

  async function load() {
    if (document.activeElement === retry) form.elements.query.focus();
    retry.hidden = true;
    status.textContent = labels.loading;
    try {
      // The window remains interactive during the remote download.
      catalog = indexCatalog(await download(), locale, categories);
      for (const key of FILTERS) {
        const choices = new Map(catalog.map(entry => [entry[key], key === 'category' ? entry.categoryLabel : entry[key]]));
        const sorted = [...choices].sort((a, b) => collator.compare(a[1], b[1]));
        form.elements[key].append(...sorted.map(([value, name]) => new Option(name, value)));
      }
      applyFilters();
    } catch {
      status.textContent = labels.error;
      retry.hidden = false;
    }
  }

  form.addEventListener('submit', event => event.preventDefault());
  form.addEventListener('input', applyFilters);
  form.addEventListener('reset', () => queueMicrotask(applyFilters));
  back.addEventListener('click', () => turnPage(-1));
  next.addEventListener('click', () => turnPage(1));
  retry.addEventListener('click', load);
  load();
}

if (typeof document !== 'undefined') {
  const panel = document.querySelector('[data-repo-panel]');
  if (panel) mount(panel);
}
