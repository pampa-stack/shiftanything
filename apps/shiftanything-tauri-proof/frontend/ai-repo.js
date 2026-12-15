import {indexCatalog, verifyEnvelope} from './repo.js';

const SOURCE = 'shift-repo-v1.signed';
const MAX_BYTES = 16 * 1024 * 1024;
const HEART = '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"><path d="M12 20.4 4.6 13a4.8 4.8 0 0 1 6.8-6.8l.6.6.6-.6a4.8 4.8 0 1 1 6.8-6.8Z"/></svg>';

function slug(url) {
  const path = url.toLowerCase().replace(/^https:\/\/github\.com\//, '').replace(/\/+$/, '');
  return 'repo-' + path.replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '');
}

function initials(name) {
  return [...name.trim()].slice(0, 2).join('').toUpperCase();
}

async function download(publicKey) {
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), 20_000);
  try {
    const response = await fetch(SOURCE, {credentials: 'omit', redirect: 'error', signal: controller.signal});
    if (!response.ok || !response.body) throw new Error('Repository catalog unavailable');
    const reader = response.body.getReader();
    const chunks = [];
    let size = 0;
    for (;;) {
      const {done, value} = await reader.read();
      if (done) break;
      size += value.byteLength;
      if (size > MAX_BYTES + 128 + 1) throw new Error('Repository catalog too large');
      chunks.push(value);
    }
    const bytes = new Uint8Array(size);
    let offset = 0;
    for (const chunk of chunks) {
      bytes.set(chunk, offset);
      offset += chunk.byteLength;
    }
    return await verifyEnvelope(bytes, publicKey);
  } finally {
    clearTimeout(timeout);
    controller.abort();
  }
}

function build(feed, catalog, locale, used) {
  const labels = feed.labels;
  const number = new Intl.NumberFormat(locale);
  const compact = new Intl.NumberFormat(locale, {notation: 'compact', maximumFractionDigits: 1});
  const day = new Intl.DateTimeFormat(locale, {dateStyle: 'medium', timeZone: 'UTC'});
  const dated = updatedAt => Number.isFinite(updatedAt) ? day.format(updatedAt) : '';
  const starTitle = entry => `${number.format(entry.stars)} · ${labels.stars}${entry.updated ? ` · ${entry.updated}` : ''}`;

  function element(tag, value, style) {
    const node = document.createElement(tag);
    if (value) node.textContent = value;
    if (style !== undefined) node.className = style;
    return node;
  }

  function externalLink(style, text, url, repo) {
    const link = element('a', text, style);
    link.href = url;
    link.target = '_blank';
    link.rel = 'noopener noreferrer';
    link.dataset.doopOn = 'click';
    link.dataset.doopAction = `url:${url}`;
    // Sotto Tauri native.js intercetta questo marcatore prima del ramo catalogo (#717):
    // ogni link del feed apre il repo con open_repo_link, mai con open_catalog_link.
    link.dataset.repoLink = repo ?? url;
    return link;
  }

  function links(into, entry) {
    const stars = externalLink('star-count', `★ ${compact.format(entry.stars)}`, `${entry.repo}/stargazers`, entry.repo);
    stars.title = starTitle(entry);
    stars.setAttribute('aria-label', starTitle(entry));
    into.append(stars, externalLink('source-link', 'GitHub', entry.repo));
  }

  function favorite(id, name) {
    const heart = element('button', '', 'favorite-btn');
    heart.type = 'button';
    heart.dataset.favoriteApp = id;
    const label = locale === 'it' ? 'Salva nei preferiti' : 'Save to favorites';
    heart.setAttribute('aria-label', `${label} · ${name}`);
    heart.title = `${label} · ${name}`;
    heart.setAttribute('aria-pressed', 'false');
    heart.innerHTML = HEART;
    return heart;
  }

  function detailButton(id, name) {
    const button = element('button', labels.details, 'btn');
    button.type = 'button';
    button.dataset.appDetail = id;
    button.setAttribute('aria-label', `${labels.details} · ${name}`);
    return button;
  }

  function datasets(entry, id) {
    return {
      app: id, name: entry.name, search: entry.search,
      provider: '', category: entry.category, level: '', stars: String(entry.stars),
      release: entry.updated ?? '', section: 'ai', programs: '', kind: 'repo',
      language: entry.language, license: entry.license,
    };
  }

  function applyDatasets(node, data) {
    for (const [key, value] of Object.entries(data)) node.dataset[key] = value;
  }

  function card(entry, id, data) {
    const cell = element('div', '', 'cell');
    applyDatasets(cell, data);
    const head = element('div', '', 'card-head');
    const mid = element('div', '', 'c-mid');
    const logo = element('span', initials(entry.name), 'icoapp product-icon logo-fallback');
    logo.setAttribute('aria-hidden', 'true');
    const names = element('div');
    const title = element('div', entry.name, 'c-name');
    title.title = entry.name;
    const byline = element('div', '', 'byline-meta');
    byline.append(element('span', `${entry.repo.split('/')[3]} · ${entry.language}`));
    links(byline, entry);
    const tag = element('div', `${labels.project} · ${entry.categoryLabel}`, 'c-tag');
    names.append(title, byline, tag);
    mid.append(logo, names);
    head.append(mid, favorite(id, entry.name));
    const preview = element('div', '', 'preview-shot');
    preview.append(element('p', entry.description[locale]));
    const badges = element('div', '', 'badges');
    badges.append(element('span', entry.license, 'bdg'));
    const alt = element('div', '', 'c-alt');
    alt.append(`${labels.audience} · `, element('b', entry.audience[locale]));
    const meta = element('div', '', 'release-meta');
    const updated = element('div');
    updated.append(element('div', labels.updated, ''), element('div', dated(entry.updatedAt)));
    const licence = element('div');
    licence.append(element('div', labels.license, ''), element('div', entry.license));
    meta.append(updated, licence);
    const acts = element('div', '', 'c-acts');
    acts.append(detailButton(id, entry.name));
    cell.append(head, preview, badges, alt, meta, acts);
    return cell;
  }

  function row(entry, id, data) {
    const line = element('div', '', 'table-row catalog-row');
    applyDatasets(line, data);
    const name = element('div', '', 'nm');
    const logo = element('span', initials(entry.name), 'icoapp product-icon small logo-fallback');
    logo.setAttribute('aria-hidden', 'true');
    const strong = element('strong', entry.name);
    name.append(logo, strong);
    const dim = element('div', entry.repo.split('/')[3], 'dim');
    const type = element('div');
    type.append(externalLink('bdg acc', labels.project, entry.repo));
    const licence = element('span', entry.license);
    const meta = element('span', '', 'byline-meta');
    links(meta, entry);
    const acts = element('div', '', 'c-acts');
    acts.append(favorite(id, entry.name), detailButton(id, entry.name));
    line.append(name, dim, type, licence, meta, acts);
    return line;
  }

  function template(entry, id) {
    const holder = element('template');
    holder.id = `app-detail-${id}`;
    const wrap = element('div', '', 'detail-wrap');
    const head = element('div', '', 'detail-head');
    const logo = element('span', initials(entry.name), 'icoapp product-icon large logo-fallback');
    logo.setAttribute('aria-hidden', 'true');
    const names = element('div');
    const title = element('h1', entry.name);
    const byline = element('div', '', 'byline-meta');
    byline.append(element('span', `${entry.repo.split('/')[3]} · ${entry.categoryLabel}`));
    links(byline, entry);
    const description = element('div', entry.description[locale], 'detail-description');
    names.append(title, byline, description);
    const actions = element('div', '', 'detail-actions');
    actions.append(favorite(id, entry.name));
    head.append(logo, names, actions);
    const facts = element('div', '', 'detail-facts');
    if (Number.isFinite(entry.updatedAt)) {
      const fact = element('div');
      const time = element('time', dated(entry.updatedAt));
      time.dateTime = entry.updated;
      const value = element('div');
      value.append(time);
      fact.append(element('div', labels.updated, 'h'), value);
      facts.append(fact);
    }
    const body = element('div', '', 'detail-body');
    const left = element('div');
    const audience = element('div', '', 'card');
    audience.append(element('div', labels.audience, 'h'), element('div', entry.audience[locale]));
    left.append(audience);
    const deets = element('div', '', 'deets');
    const type = element('div', '', 'card');
    const typeValue = element('div');
    typeValue.append(externalLink('bdg acc', labels.project, entry.repo));
    type.append(element('div', labels.type, 'h'), typeValue);
    const licence = element('div', '', 'card');
    const licenceGrid = element('div', '', 'detail-grid-meta');
    const licenceCell = element('div');
    const licenceValue = element('div');
    licenceValue.append(externalLink('btn', entry.license, entry.repo));
    licenceCell.append(element('div', labels.license, 'h'), licenceValue);
    licenceGrid.append(licenceCell);
    licence.append(licenceGrid);
    const linkCard = element('div', '', 'card');
    const linkWrap = element('div', '', 'links');
    linkWrap.append(externalLink('btn', labels.open, entry.repo));
    linkCard.append(linkWrap);
    const free = element('div', '', 'card');
    const freeText = element('div', `${labels.free} · ${labels.reason}`);
    free.append(freeText);
    deets.append(type, licence, linkCard, free);
    body.append(left, deets);
    wrap.append(head, facts, body);
    holder.content.append(wrap);
    return holder;
  }

  const owned = new Set([...catalog.querySelectorAll('[data-section="ai"] a.source-link')]
    .map(link => link.href.toLowerCase().replace(/\/+$/, '')));
  const items = [];
  const categories = new Map();
  const languages = new Map();
  const licenses = new Map();
  for (const entry of feed.entries) {
    if (owned.has(entry.repo.toLowerCase())) continue;
    let id = slug(entry.repo);
    for (let n = 2; used.has(id); n++) id = `${slug(entry.repo)}-${n}`;
    used.add(id);
    const data = datasets(entry, id);
    items.push({id, cell: card(entry, id, data), row: row(entry, id, data), template: template(entry, id), search: data.search});
    categories.set(entry.category, entry.categoryLabel);
    languages.set(entry.language, entry.language);
    licenses.set(entry.license, entry.license);
  }
  return {items, categories: [...categories], languages: [...languages], licenses: [...licenses]};
}

export async function loadFeed() {
  const dataElement = document.querySelector('[data-feed-data]');
  const catalog = document.querySelector('[data-catalog]');
  if (!dataElement || !catalog) return 'skipped';
  if (typeof window.__aiFeedAdd !== 'function') return 'skipped';
  const feed = JSON.parse(dataElement.textContent);
  const locale = document.documentElement.lang === 'it' ? 'it' : 'en';
  const categories = new Map(Object.entries(feed.categories));
  const invoke = window.__TAURI__?.core?.invoke;
  let document_;
  if (invoke) {
    const bytes = new Uint8Array(await invoke('repo_catalog'));
    document_ = JSON.parse(new TextDecoder('utf-8', {fatal: true}).decode(bytes));
  } else {
    document_ = await download(feed.key);
  }
  const entries = indexCatalog(document_, locale, categories);
  const built = build({entries, labels: feed.labels}, catalog, locale, new Set());
  if (built.items.length) window.__aiFeedAdd(built);
  return built.items.length ? 'added' : 'empty';
}

function alertBox(catalog, labels, onRetry) {
  let box = catalog.querySelector('[data-feed-error]');
  if (box) return box;
  box = document.createElement('div');
  box.className = 'catalog-empty';
  box.dataset.feedError = '';
  box.hidden = true;
  const text = document.createElement('p');
  text.setAttribute('role', 'alert');
  text.textContent = labels.error;
  const retry = document.createElement('button');
  retry.type = 'button';
  retry.className = 'btn';
  retry.dataset.feedRetry = '';
  retry.textContent = labels.retry;
  retry.addEventListener('click', onRetry);
  box.append(text, retry);
  catalog.prepend(box);
  return box;
}

async function start() {
  const catalog = document.querySelector('[data-catalog]');
  const dataElement = document.querySelector('[data-feed-data]');
  if (!catalog || !dataElement || typeof window.__aiFeedAdd !== 'function') return;
  const feed = JSON.parse(dataElement.textContent);
  const root = document.querySelector('.app');
  const box = alertBox(catalog, feed.labels, () => void run());
  const syncAlert = () => {
    box.hidden = box.dataset.failed !== 'true' || root.dataset.section !== 'ai';
  };
  new MutationObserver(syncAlert).observe(root, {attributes: true, attributeFilter: ['data-section']});
  const run = async () => {
    try {
      const result = await loadFeed();
      if (result === 'added' || result === 'empty') {
        delete box.dataset.failed;
        box.hidden = true;
      }
    } catch {
      box.dataset.failed = 'true';
      syncAlert();
    }
  };
  const applyHash = () => {
    if (location.hash !== '#repo') return;
    document.querySelector('[data-section-tab="ai"]')?.click();
    const kind = document.querySelector('[data-catalog-kind="repo"]');
    if (kind?.getAttribute('aria-pressed') !== 'true') kind.click();
  };
  window.addEventListener('hashchange', applyHash);
  await run();
  applyHash();
}

if (typeof document !== 'undefined') {
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', () => void start(), {once: true});
  else void start();
}
