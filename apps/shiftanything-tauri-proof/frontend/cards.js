/* Cards that come in the signed catalog file (#81). Rust sends them before the page's own scripts as window.__shiftCards:
   {new: [card…], patches: [{id, search?, description?, alternatives?, stars?, release?, popularity?}…]}.
   A new card is drawn here in the three views (grid, list row, detail template); a card already written in the page only has
   the fields the file may change updated in place. Everything from the file is written as text or as an attribute value
   through the DOM (createElement, textContent, setAttribute): never as markup, so nothing in it can become an element.
   Each card is drawn on its own: one that fails leaves the others and the installs working (see window.__shiftCardsDrawn). */
(() => {
  const data = window.__shiftCards || {};
  const language = document.documentElement.lang === 'it' ? 'it' : 'en';
  const it = language === 'it';
  const drawn = new Set();
  const failed = [];
  window.__shiftCardsDrawn = {drawn, failed};
  const grid = document.querySelector('[data-catalog-grid]');
  const rows = document.querySelector('[data-catalog-rows]');
  const templates = document.querySelector('[data-detail-templates]');
  if (!grid || !rows || !templates) return;

  const T = it ? {
    desktop: 'App desktop', selfHosted: 'Self-hosted', alternative: 'Alternativa a', updated: 'Ultimo aggiornamento', size: 'Dimensione download',
    notStated: 'Non indicata', version: 'Versione', license: 'Licenza', platforms: 'Piattaforme documentate', site: 'Sito ufficiale',
    images: 'Fonte delle immagini', review: 'Verifica da fonti pubbliche', save: 'Salva nei preferiti', view: 'Vedi scheda', install: 'Installa',
    readOnly: 'Prova di sola lettura', noPreview: 'Anteprima non disponibile', stars: 'Stelle GitHub', flathub: 'Installazioni Flathub',
    code: 'Codice', repo: 'Codice sorgente', github: 'GitHub', agent: 'Controllo con un agente', screenshot: 'Screenshot', added: 'Aggiunta online',
    addedTip: 'Questa scheda è arrivata dall’elenco online e non è nella versione dell’app: si può vedere e aprire, non installare.',
    mcp: 'MCP disponibile', community: 'MCP della community', communityShort: 'MCP community', cli: 'Controllo CLI', api: 'Controllo API',
    none: 'Nessuna API, CLI o MCP trovata', licenseMissing: 'licenza non indicata',
  } : {
    desktop: 'Desktop app', selfHosted: 'Self-hosted', alternative: 'Alternative to', updated: 'Last updated', size: 'Download size',
    notStated: 'Not stated', version: 'Version', license: 'License', platforms: 'Documented platforms', site: 'Official site',
    images: 'Image source', review: 'Checked against public sources', save: 'Save to favorites', view: 'View app', install: 'Install',
    readOnly: 'Read-only proof', noPreview: 'Preview unavailable', stars: 'GitHub stars', flathub: 'Flathub installs',
    code: 'Code', repo: 'Source code', github: 'GitHub', agent: 'Agent control', screenshot: 'Screenshot', added: 'Added online',
    addedTip: 'This card came from the online list and is not in this version of the app: it can be viewed and opened, not installed.',
    mcp: 'MCP available', community: 'Community MCP', communityShort: 'Community MCP', cli: 'CLI control', api: 'API control',
    none: 'No API, CLI or MCP found', licenseMissing: 'License not stated',
  };
  const MISSING = 'data:image/svg+xml,%3Csvg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/%3E';
  const HEART = 'M12 20.4 4.6 13a4.8 4.8 0 0 1 6.8-6.8l.6.6.6-.6a4.8 4.8 0 1 1 6.8 6.8Z';
  const PLATFORMS = [['macos', 'macOS', 'brand/macos.svg'], ['windows', 'Windows', 'brand/windows.png'], ['linux', 'Linux', 'brand/linux.png']];
  const categories = new Map([...document.querySelectorAll('[data-filter="category"] option')].map(option => [option.value, option.textContent]));
  const dateFormat = new Intl.DateTimeFormat(it ? 'it-IT' : 'en-GB', {day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC'});
  const numberFormat = new Intl.NumberFormat(language);
  const fmt = window.shiftFormat;

  // ---- building blocks: values only ever go through setAttribute and text nodes ------------------------------------
  const https = url => typeof url === 'string' && url.startsWith('https://');
  function el(tag, attributes, ...children) {
    const node = document.createElement(tag);
    for (const [name, value] of Object.entries(attributes || {})) {
      if (value === undefined || value === null || value === false) continue;
      node.setAttribute(name, value === true ? '' : String(value));
    }
    for (const child of children) if (child !== undefined && child !== null && child !== false) node.append(child);
    return node;
  }
  function anchor(className, url, text, extra) {
    if (!https(url)) return null;
    return el('a', {class: className, href: url, target: '_blank', rel: 'noopener noreferrer', ...extra}, text);
  }
  function heart(id, name) {
    const label = `${T.save} · ${name}`;
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    for (const [key, value] of Object.entries({viewBox: '0 0 24 24', 'aria-hidden': 'true', fill: 'none', stroke: 'currentColor', 'stroke-width': '1.7', 'stroke-linejoin': 'round'})) {
      svg.setAttribute(key, value);
    }
    const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    path.setAttribute('d', HEART);
    svg.append(path);
    return el('button', {type: 'button', class: 'favorite-btn', 'data-favorite-app': id, 'aria-label': label, title: label, 'aria-pressed': 'false'}, svg);
  }
  const date = iso => {
    const day = new Date(`${iso}T00:00:00Z`);
    return Number.isNaN(day.getTime()) ? String(iso) : dateFormat.format(day);
  };
  const timeTag = iso => el('time', {datetime: iso}, date(iso));
  const platformsOf = card => {
    const found = new Set([...(card.release?.packages || []).map(item => item.platform), ...(card.distribution || []).map(item => item.platform), ...Object.keys(card.platform_support || {})]);
    return PLATFORMS.filter(([key]) => found.has(key));
  };
  const star = card => card.stars ? {text: `★ ${fmt.count(card.stars.count, language)}`, count: card.stars.count, date: card.stars.date, label: T.stars, href: `${card.repo}/stargazers`}
    : card.popularity ? {text: `${fmt.count(card.popularity.count, language)} Flathub`, count: card.popularity.count, date: card.popularity.date, label: T.flathub, href: card.popularity.page} : null;
  function starLink(card) {
    const found = star(card);
    if (!found) return null;
    const title = `${numberFormat.format(found.count)} · ${found.label} · ${found.date}`;
    return anchor('star-count', found.href, found.text, {title, 'aria-label': title});
  }
  const sourceLink = card => anchor('source-link', card.repo, card.repo.startsWith('https://github.com/') ? T.github : T.code);

  // The agent label: the same rule as tools/etichette_agente.py and agent_control::best_label.
  function agentLabel(entries) {
    if (!Array.isArray(entries) || !entries.length) return null;
    if (entries[0].kind === 'none') return {kind: 'none', text: T.none, short: T.none, source: entries[0].source};
    const community = entries.filter(entry => entry.kind === 'mcp' && !entry.official && Number.isInteger(entry.stars) && entry.stars >= 5);
    const official = entries.find(entry => entry.kind === 'mcp' && entry.official);
    if (official) return {kind: 'mcp', text: T.mcp, short: T.mcp, source: official.source};
    if (community.length) {
      const best = community.reduce((a, b) => (b.stars > a.stars ? b : a));
      const licence = best.license && best.license.toUpperCase() !== 'NOASSERTION' ? best.license : T.licenseMissing;
      return {kind: 'community_mcp', text: `${T.community} · ★ ${best.stars} · ${licence}`, short: `${T.communityShort} · ★ ${best.stars} · ${licence}`, source: best.source};
    }
    for (const kind of ['cli', 'api']) {
      const found = entries.find(entry => entry.kind === kind);
      if (found) return {kind, text: kind === 'cli' ? T.cli : T.api, short: kind === 'cli' ? T.cli : T.api, source: found.source};
    }
    return null;
  }
  function agentBadge(label, full) {
    if (!label) return null;
    const title = !full && label.short !== label.text ? label.text : undefined;
    return anchor(label.kind === 'none' ? 'bdg' : 'bdg acc', label.source, full ? label.text : label.short, {'data-agent-label': label.kind, title});
  }

  const searchText = card => [card.name, card.author, ...card.alternatives, card.description.it, card.description.en].join(' ');
  function dataset(card) {
    return {
      'data-app': card.id, 'data-name': card.name, 'data-search': searchText(card), 'data-provider': card.author, 'data-category': card.category,
      'data-level': card.level, 'data-stars': card.stars ? card.stars.count : card.popularity ? card.popularity.count : -1, 'data-release': card.release?.date || '',
    };
  }
  const image = (className, alt, loading) => el('img', {class: className, src: MISSING, alt, loading});
  const alternatives = card => card.alternatives.join(', ');
  const primaryAction = card => card.delivery === 'repo'
    ? anchor('btn', card.repo, T.repo, {'data-catalog-link': card.id})
    : el('button', {class: 'btn', type: 'button', 'data-native-app': card.id, disabled: true, title: T.readOnly}, T.install);

  // ---- the three views ------------------------------------------------------------------------------------------
  function drawCell(card) {
    const label = agentLabel(card.agent);
    const platforms = platformsOf(card);
    const badges = el('div', {class: 'badges'},
      el('span', {class: 'bdg'}, ({'self-hosted': T.selfHosted, repo: T.repo})[card.delivery] || T.desktop),
      el('span', {class: 'bdg acc remote-badge', title: T.addedTip}, T.added),
      agentBadge(label, false),
      platforms.length ? el('span', {class: 'platform-badges', role: 'group', 'aria-label': T.platforms}, ...platforms.map(([key, name, icon]) =>
        el('span', {class: 'bdg', 'data-platform': key, title: name}, el('img', {class: '', src: icon, alt: name, loading: 'eager'})))) : null);
    return el('div', {class: 'cell', ...dataset(card)},
      el('div', {class: 'card-head'},
        el('div', {class: 'c-mid'},
          image('icoapp product-icon', '', 'lazy'),
          el('div', null,
            el('div', {class: 'c-name', title: card.name}, card.name),
            el('div', {class: 'byline-meta'}, el('span', null, card.author), starLink(card), sourceLink(card)),
            el('div', {class: 'c-tag'}, card.description[language]))),
        heart(card.id, card.name)),
      el('button', {class: 'preview-shot', type: 'button', 'data-app-detail': card.id, 'aria-label': `${T.view} · ${card.name}`, 'data-preview-error': T.noPreview},
        image('', card.name, 'lazy')),
      badges,
      el('div', {class: 'c-alt'}, ...(card.alternatives.length ? [`${T.alternative} · `, el('b', null, alternatives(card))] : [])),
      el('div', {class: 'release-meta'},
        el('div', null, el('div', {class: ''}, T.updated), el('div', null, card.release?.date ? timeTag(card.release.date) : T.notStated)),
        el('div', null, el('div', {class: ''}, T.size), el('div', null, T.notStated))),
      el('div', {class: 'c-acts'},
        primaryAction(card),
        el('button', {type: 'button', class: 'btn', 'data-app-detail': card.id}, T.view)));
  }

  function drawRow(card) {
    const badge = agentBadge(agentLabel(card.agent), false);
    return el('div', {class: 'table-row catalog-row', ...dataset(card)},
      el('div', {class: 'nm'}, image('icoapp product-icon small', '', 'lazy'), el('strong', null, card.name)),
      el('div', {class: 'dim'}, card.author),
      el('div', null, badge),
      el('span', null, card.license),
      el('span', {class: 'byline-meta'}, starLink(card), sourceLink(card)),
      el('div', {class: 'c-acts'},
        heart(card.id, card.name),
        primaryAction(card),
        el('button', {class: 'btn', type: 'button', 'data-app-detail': card.id}, T.view)));
  }

  function drawDetail(card) {
    const platforms = platformsOf(card).map(([, name]) => name).join(' · ');
    const label = agentLabel(card.agent);
    const links = [
      anchor('btn', card.website, T.site),
      card.media_source ? anchor('btn', card.media_source, T.images) : null,
      anchor('btn', card.review?.source, T.review),
    ];
    const shots = card.screenshots.filter(https);
    const thumbs = shots.map((url, index) => el('button', {type: 'button', 'data-shot': MISSING, 'data-shot-origin': MISSING, 'aria-label': `${T.screenshot} ${index + 1}`, 'aria-pressed': index === 0 ? 'true' : 'false'},
      image('', '', 'lazy')));
    const deets = el('div', {class: 'deets'},
      label ? el('div', {class: 'card'}, el('div', {class: 'h'}, T.agent), el('div', null, agentBadge(label, true))) : null,
      card.alternatives.length ? el('div', {class: 'card'}, el('div', {class: 'h'}, T.alternative), el('div', null, alternatives(card))) : null,
      el('div', {class: 'card'}, el('div', {class: 'detail-grid-meta'},
        el('div', null, el('div', {class: 'h'}, T.license), el('div', null, anchor('btn', card.license_url, card.license) || card.license)),
        platforms ? el('div', null, el('div', {class: 'h'}, T.platforms), el('div', null, platforms)) : null)),
      el('div', {class: 'card'}, el('div', {class: 'h'}, T.added), el('div', {class: 'links'}, ...links)));
    const wrap = el('div', {class: 'detail-wrap'},
      el('div', {class: 'detail-head'},
        image('icoapp product-icon large', '', 'eager'),
        el('div', null,
          el('h1', null, card.name),
          el('div', {class: 'byline-meta'}, el('span', null, `${card.author} · ${categories.get(card.category) || card.category}`), starLink(card), sourceLink(card)),
          el('div', {class: 'detail-description'}, card.description[language])),
        el('div', {class: 'detail-actions'}, heart(card.id, card.name), primaryAction(card))),
      el('div', {class: 'detail-facts'},
        el('div', null, el('div', {class: 'h'}, T.version), el('div', null, card.release?.version || T.notStated)),
        el('div', null, el('div', {class: 'h'}, T.updated), el('div', null, card.release?.date ? timeTag(card.release.date) : T.notStated)),
        el('div', null, el('div', {class: 'h'}, T.size), el('div', null, T.notStated))),
      el('div', {class: 'detail-body'},
        el('div', null, el('div', {class: 'detail-shot', 'data-preview-error': T.noPreview}, image('', card.name, 'eager')), el('div', {class: 'thumbs'}, ...thumbs)),
        deets));
    const template = el('template', {id: `app-detail-${card.id}`});
    template.content.append(wrap);
    return template;
  }

  // ---- a card already in the page: only the fields the file may change -------------------------------------------
  // One pass over the grid and the list, so that each update finds its nodes without searching the page.
  let index;
  const where = id => {
    if (!index) {
      index = new Map();
      for (const node of [...grid.children, ...rows.children]) {
        const key = node.dataset?.app;
        if (key !== undefined) index.set(key, [...(index.get(key) || []), node]);
      }
    }
    return {nodes: index.get(id) || [], detail: document.getElementById(`app-detail-${id}`)?.content};
  };
  function setStar(link, found, written) {
    const label = /^[^·]*· (.*) · \d{4}-\d{2}-\d{2}$/.exec(link.getAttribute('title') || '')?.[1];
    if (!label) return;
    const whole = `${written.whole} · ${label} · ${found.date}`;
    link.setAttribute('title', whole);
    link.setAttribute('aria-label', whole);
    link.textContent = link.textContent.startsWith('★') ? `★ ${written.short}` : `${written.short} Flathub`;
  }
  // `only`: the content of a detail template that has just been loaded (#704); the page's own nodes were done at the start.
  function patchOne(patch, only) {
    const found = where(patch.id);
    const nodes = only ? [] : found.nodes;
    const detail = only || found.detail;
    const scopes = [...nodes, ...(detail ? [detail] : [])];
    if (patch.search !== undefined) for (const node of nodes) node.setAttribute('data-search', patch.search);
    if (patch.description) {
      for (const scope of scopes) for (const target of scope.querySelectorAll('.c-tag, .detail-description')) target.textContent = patch.description[language];
    }
    if (patch.alternatives) {
      const list = patch.alternatives.join(', ');
      for (const node of nodes.filter(node => node.classList.contains('cell'))) {
        const target = node.querySelector('.c-alt');
        if (target) target.replaceChildren(...(patch.alternatives.length ? [`${T.alternative} · `, el('b', null, list)] : []));
      }
      for (const card of detail?.querySelectorAll('.deets .card') || []) {
        if (card.querySelector('.h')?.textContent === T.alternative && card.lastElementChild) card.lastElementChild.textContent = list;
      }
    }
    for (const group of ['stars', 'popularity']) {
      if (!patch[group]) continue;
      const wanted = group === 'stars' ? link => link.textContent.startsWith('★') : link => link.textContent.endsWith('Flathub');
      const written = {whole: numberFormat.format(patch[group].count), short: fmt.count(patch[group].count, language)};
      for (const scope of scopes) for (const link of scope.querySelectorAll('.star-count')) if (wanted(link)) setStar(link, patch[group], written);
      for (const node of nodes) node.setAttribute('data-stars', patch[group].count);
    }
    if (patch.release) {
      for (const node of nodes) node.setAttribute('data-release', patch.release.date);
      for (const time of scopes.flatMap(scope => [...scope.querySelectorAll('.release-meta time, .detail-facts time')])) {
        time.setAttribute('datetime', patch.release.date);
        time.textContent = date(patch.release.date);
      }
      const version = detail?.querySelector('.detail-facts > div:first-child > div:last-child');
      if (version && patch.release.version) version.textContent = patch.release.version;
    }
  }

  // ---- go ---------------------------------------------------------------------------------------------------------
  for (const card of data.new || []) {
    try {
      const cell = drawCell(card);
      const row = drawRow(card);
      const detail = drawDetail(card);
      // Numbers are localized before anything is in the page, and the card goes in only when all three views exist:
      // a card is never half in the page, and one that fails here never reaches it.
      for (const node of [cell, row, detail.content]) fmt?.localizeCatalog?.(node);
      grid.append(cell);
      rows.append(row);
      templates.append(detail);
      drawn.add(card.id);
    } catch (error) {
      failed.push(String(card?.id));
      console.warn('Card from the signed file not drawn', error);
    }
  }
  // Details come in lots when one opens: the update of a card that is not drawn yet is applied as its template arrives.
  const patchesOf = new Map();
  for (const patch of data.patches || []) patchesOf.set(patch.id, [...(patchesOf.get(patch.id) || []), patch]);
  window.shiftDetails?.onTemplate(template => {
    for (const patch of patchesOf.get(template.id.slice('app-detail-'.length)) || []) patchOne(patch, template.content);
  });
  for (const patch of data.patches || []) {
    try {
      patchOne(patch);
    } catch (error) {
      console.warn('Card update from the signed file not applied', error);
    }
  }
})();
