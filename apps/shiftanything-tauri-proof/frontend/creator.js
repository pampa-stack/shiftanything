// Sezione Creator (#212): elenco, schede dai dati pubblici di crates/core/creator.json,
// 6 filtri (paese, lingua, tipo di contenuto, argomento, livello, seguaci), ricerca, ordinamento
// e Preferiti integrati con lo store nativo. Link solo ai canali ufficiali e alle fonti verificate.
(() => {
  const panel = document.querySelector('[data-creator-panel]');
  if (!panel) return;
  const payloadEl = panel.querySelector('[data-creator-data]');
  if (!payloadEl) return;
  const data = JSON.parse(payloadEl.textContent);
  const lang = document.documentElement.lang === 'en' ? 'en' : 'it';
  const labels = data.labels;
  const ui = labels.ui;

  const grid = panel.querySelector('[data-creator-grid]');
  const mainEl = panel.querySelector('[data-creator-main]');
  const tabpanelEl = panel.querySelector('[data-creator-tabpanel]');
  const titleEl = panel.querySelector('[data-creator-title]');
  const countEl = panel.querySelector('[data-creator-count]');
  const emptyEl = panel.querySelector('[data-creator-empty]');
  const emptyTextEl = panel.querySelector('[data-creator-empty-text]');
  const emptyResetBtn = panel.querySelector('[data-creator-empty-reset]');
  const searchInput = panel.querySelector('[data-creator-search]');
  const resetBtn = panel.querySelector('[data-creator-reset]');
  const tabs = [...panel.querySelectorAll('[data-creator-tab]')];
  const topicButtons = [...panel.querySelectorAll('[data-creator-topic]')];

  const select = key => panel.querySelector(`[data-creator-filter="${key}"]`);
  const countrySelect = select('country');
  const languageSelect = select('language');
  const contentTypeSelect = select('content_type');
  const topicSelect = select('topic');
  const levelSelect = select('level');
  const followersSelect = select('followers_min');
  const sortSelect = select('sort');
  const filterSelects = [countrySelect, languageSelect, contentTypeSelect, topicSelect, levelSelect, followersSelect];

  const numberFormatter = new Intl.NumberFormat(lang, { useGrouping: true });
  const dateFormatter = new Intl.DateTimeFormat(lang, { year: 'numeric', month: 'short', day: 'numeric', timeZone: 'UTC' });
  const compareText = new Intl.Collator(lang, { sensitivity: 'base', numeric: true });
  const normalize = text => String(text || '').normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase();

  let favorites = new Set();
  let favoritesOnly = false;
  let searchTimer;

  function formatDate(iso) {
    if (!iso || iso.length !== 10) return iso || '';
    const date = new Date(`${iso}T00:00:00Z`);
    return Number.isFinite(date.getTime()) ? dateFormatter.format(date) : iso;
  }

  function hostOf(url) {
    try {
      return new URL(url).hostname.replace(/^www\./, '');
    } catch {
      return url;
    }
  }

  function initialsOf(name) {
    const parts = String(name || '').trim().split(/\s+/).filter(Boolean);
    if (parts.length >= 2) return ([...parts[0]][0] + [...parts[1]][0]).toUpperCase();
    return [...(parts[0] || '?')].slice(0, 2).join('').toUpperCase();
  }

  function makeHeartSvg() {
    const ns = 'http://www.w3.org/2000/svg';
    const svg = document.createElementNS(ns, 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('aria-hidden', 'true');
    svg.setAttribute('fill', 'none');
    svg.setAttribute('stroke', 'currentColor');
    svg.setAttribute('stroke-width', '1.7');
    svg.setAttribute('stroke-linejoin', 'round');
    const path = document.createElementNS(ns, 'path');
    path.setAttribute('d', 'M12 20.4 4.6 13a4.8 4.8 0 0 1 6.8-6.8l.6.6.6-.6a4.8 4.8 0 1 1 6.8 6.8Z');
    svg.append(path);
    return svg;
  }

  function buildCard(entry) {
    const maxFollowers = entry.channels.reduce((best, ch) => Math.max(best, Number(ch.followers) || 0), 0);
    const latestContent = entry.channels.reduce((best, ch) => (ch.last_content_on > best ? ch.last_content_on : best), '');

    const card = document.createElement('article');
    card.className = 'creator-card';
    card.dataset.creatorId = entry.id;
    card.dataset.creatorCountry = entry.country ?? '__none__';
    card.dataset.creatorLanguages = entry.languages.join(' ');
    card.dataset.creatorTypes = entry.content_types.join(' ');
    card.dataset.creatorTopics = entry.topics.join(' ');
    card.dataset.creatorLevel = entry.level;
    card.dataset.creatorFollowers = String(maxFollowers);
    card.dataset.creatorRecent = latestContent;

    const head = document.createElement('header');
    head.className = 'creator-card-head';

    const avatar = document.createElement('span');
    avatar.className = 'creator-avatar';
    avatar.setAttribute('aria-hidden', 'true');
    avatar.textContent = initialsOf(entry.name);
    if (entry.has_image) avatar.dataset.creatorImage = entry.id;

    const headMain = document.createElement('div');
    headMain.className = 'creator-head-main';

    const name = document.createElement('h2');
    name.id = `creator-name-${entry.id}`;
    name.className = 'creator-name';
    name.textContent = entry.name;
    name.title = entry.name;
    card.setAttribute('aria-labelledby', name.id);

    const metaLine = document.createElement('p');
    metaLine.className = 'creator-meta-line';
    metaLine.append(entry.languages.map(code => labels.language[code] || code).join(' · '));
    if (entry.country) {
      const countryName = labels.country[entry.country] || entry.country;
      metaLine.append(' · ');
      if (entry.country_source) {
        const countryLink = document.createElement('a');
        countryLink.className = 'creator-country-link';
        countryLink.href = entry.country_source;
        countryLink.target = '_blank';
        countryLink.rel = 'noopener noreferrer';
        countryLink.dataset.catalogLink = entry.id;
        countryLink.dataset.creatorCountryLink = '';
        countryLink.textContent = countryName;
        countryLink.setAttribute('aria-label', `${countryName} · ${ui.paese_dichiarato} · ${entry.name}`);
        metaLine.append(countryLink);
      } else {
        metaLine.append(countryName);
      }
    }
    headMain.append(name, metaLine);

    const heart = document.createElement('button');
    heart.type = 'button';
    heart.className = 'favorite-btn';
    heart.dataset.favoriteApp = entry.id;
    heart.setAttribute('aria-pressed', 'false');
    const heartLabel = `${ui.salva_preferito} · ${entry.name}`;
    heart.setAttribute('aria-label', heartLabel);
    heart.title = heartLabel;
    heart.append(makeHeartSvg());

    head.append(avatar, headMain, heart);

    const desc = document.createElement('p');
    desc.className = 'creator-desc';
    desc.textContent = entry.description;

    const badges = document.createElement('div');
    badges.className = 'creator-badges';
    const levelBadge = document.createElement('span');
    levelBadge.className = 'bdg acc';
    levelBadge.dataset.creatorLevelBadge = '';
    levelBadge.textContent = labels.level[entry.level] || entry.level;
    badges.append(levelBadge);
    for (const topic of entry.topics) {
      const tag = document.createElement('span');
      tag.className = 'bdg';
      tag.textContent = labels.topic[topic] || topic;
      badges.append(tag);
    }

    const channelsList = document.createElement('ul');
    channelsList.className = 'creator-channels';
    channelsList.setAttribute('aria-label', `${ui.canali} · ${entry.name}`);
    for (const channel of entry.channels) {
      const item = document.createElement('li');
      item.className = 'creator-channel';

      const top = document.createElement('div');
      top.className = 'creator-channel-top';

      const link = document.createElement('a');
      link.className = 'creator-channel-link';
      link.href = channel.url;
      link.target = '_blank';
      link.rel = 'noopener noreferrer';
      link.dataset.catalogLink = entry.id;
      link.dataset.creatorOfficialLink = '';
      const typeLabel = labels.content_type[channel.type] || channel.type;
      link.textContent = `${typeLabel} ↗`;
      link.setAttribute('aria-label', `${typeLabel} · ${entry.name}`);

      const followers = document.createElement('span');
      followers.className = 'creator-followers';
      followers.textContent = `${numberFormatter.format(channel.followers)} ${ui.seguaci_unita}`;

      top.append(link, followers);

      const meta = document.createElement('div');
      meta.className = 'creator-channel-meta';

      const sourceLink = document.createElement('a');
      sourceLink.className = 'creator-source-link';
      sourceLink.href = channel.followers_source;
      sourceLink.target = '_blank';
      sourceLink.rel = 'noopener noreferrer';
      sourceLink.dataset.catalogLink = entry.id;
      sourceLink.dataset.creatorSourceLink = '';
      const sourceHost = hostOf(channel.followers_source);
      sourceLink.textContent = sourceHost;
      sourceLink.setAttribute('aria-label', `${sourceHost} · ${ui.fonte} · ${entry.name}`);

      const checkedTime = document.createElement('time');
      checkedTime.dateTime = channel.followers_checked_on;
      checkedTime.textContent = formatDate(channel.followers_checked_on);

      const latestLabel = formatDate(channel.last_content_on);
      const latestLink = document.createElement('a');
      latestLink.className = 'creator-source-link';
      latestLink.href = channel.url;
      latestLink.target = '_blank';
      latestLink.rel = 'noopener noreferrer';
      latestLink.dataset.catalogLink = entry.id;
      latestLink.dataset.creatorLatestLink = '';
      latestLink.setAttribute('aria-label', `${latestLabel} · ${ui.ultimo_contenuto} · ${typeLabel} · ${entry.name}`);

      const lastTime = document.createElement('time');
      lastTime.dateTime = channel.last_content_on;
      lastTime.textContent = latestLabel;
      latestLink.append(lastTime);

      meta.append(`${ui.fonte}: `, sourceLink, ' · ', checkedTime, ` · ${ui.ultimo_contenuto}: `, latestLink);
      item.append(top, meta);
      channelsList.append(item);
    }

    card.append(head, desc, badges, channelsList);

    const searchIndex = normalize([
      entry.name,
      entry.description,
      entry.country ? `${entry.country} ${labels.country[entry.country] || ''}` : labels.country.__none__,
      ...entry.languages.map(code => `${code} ${labels.language[code] || ''}`),
      ...entry.content_types.map(kind => `${kind} ${labels.content_type[kind] || ''}`),
      ...entry.topics.map(topic => `${topic} ${labels.topic[topic] || ''}`),
      labels.level[entry.level] || entry.level,
      ...entry.channels.map(ch => `${labels.content_type[ch.type] || ch.type} ${hostOf(ch.url)}`),
    ].join(' '));

    return { entry, card, maxFollowers, latestContent, searchIndex };
  }

  const items = data.entries.map(buildCard);
  const entryIds = new Set(items.map(item => item.entry.id));

  const sorters = {
    followers: (a, b) => (b.maxFollowers - a.maxFollowers) || compareText.compare(a.entry.name, b.entry.name),
    recent: (a, b) => b.latestContent.localeCompare(a.latestContent) || (b.maxFollowers - a.maxFollowers) || compareText.compare(a.entry.name, b.entry.name),
    name: (a, b) => compareText.compare(a.entry.name, b.entry.name),
  };

  function hasActiveFilters() {
    return Boolean(
      searchInput.value.trim()
      || countrySelect.value
      || languageSelect.value
      || contentTypeSelect.value
      || topicSelect.value
      || levelSelect.value
      || followersSelect.value
    );
  }

  function formatStatus(shown) {
    const unit = shown === 1 ? ui.unita_sing : ui.unita_plur;
    if (shown === items.length && !favoritesOnly && !hasActiveFilters()) {
      return ui.stato_barra
        .replace('{n}', numberFormatter.format(shown))
        .replace('{u}', unit);
    }
    return ui.stato_barra_filtrati
      .replace('{n}', numberFormatter.format(shown))
      .replace('{tot}', numberFormatter.format(items.length))
      .replace('{u}', ui.unita_plur);
  }

  function render({ reorder = false } = {}) {
    const queryWords = normalize(searchInput.value).trim().split(/\s+/).filter(Boolean);
    const wantedCountry = countrySelect.value;
    const wantedLanguage = languageSelect.value;
    const wantedType = contentTypeSelect.value;
    const wantedTopic = topicSelect.value;
    const wantedLevel = levelSelect.value;
    const minFollowers = followersSelect.value ? Number(followersSelect.value) : 0;

    if (reorder) {
      const compare = sorters[sortSelect.value] || sorters.followers;
      items.sort(compare);
      grid.append(...items.map(item => item.card));
    }

    const topicCounts = new Map();
    let totalInScope = 0;
    let shown = 0;

    for (const item of items) {
      const { entry, card, maxFollowers, searchIndex } = item;
      const inScope = (!favoritesOnly || favorites.has(entry.id))
        && (!wantedCountry || (wantedCountry === '__none__' ? entry.country === null : entry.country === wantedCountry))
        && (!wantedLanguage || entry.languages.includes(wantedLanguage))
        && (!wantedType || entry.content_types.includes(wantedType))
        && (!wantedLevel || entry.level === wantedLevel)
        && (!minFollowers || maxFollowers > minFollowers)
        && queryWords.every(word => searchIndex.includes(word));

      if (inScope) {
        totalInScope += 1;
        for (const topic of entry.topics) {
          topicCounts.set(topic, (topicCounts.get(topic) || 0) + 1);
        }
      }
      const visible = inScope && (!wantedTopic || entry.topics.includes(wantedTopic));
      if (card.hidden === visible) card.hidden = !visible;
      if (visible) shown += 1;
    }

    const unit = shown === 1 ? ui.unita_sing : ui.unita_plur;
    countEl.textContent = `${numberFormatter.format(shown)} ${unit}`;

    const statusText = formatStatus(shown);
    panel.dataset.status = statusText;
    if (!panel.hidden) {
      const statusLead = document.querySelector('footer.status > span:not([class])');
      if (statusLead && statusLead.dataset.catalogStatus !== undefined) {
        statusLead.textContent = statusText;
      }
    }

    if (favoritesOnly) titleEl.textContent = ui.preferiti;
    else if (wantedTopic) titleEl.textContent = labels.topic[wantedTopic] || wantedTopic;
    else titleEl.textContent = ui.tutti;

    if (tabpanelEl) {
      tabpanelEl.setAttribute('aria-labelledby', favoritesOnly ? 'creator-tab-favorites' : 'creator-tab-catalog');
    }

    const hadEmptyResetFocus = document.activeElement === emptyResetBtn;
    const hasCreatorFavorite = [...favorites].some(id => entryIds.has(id));
    emptyEl.hidden = shown > 0;
    if (shown === 0) {
      const emptyBecauseNoFavorites = favoritesOnly && !hasCreatorFavorite && !hasActiveFilters();
      emptyTextEl.textContent = emptyBecauseNoFavorites ? ui.nessun_preferito : ui.nessuno;
      emptyResetBtn.hidden = emptyBecauseNoFavorites;
    }
    if (hadEmptyResetFocus && (emptyEl.hidden || emptyResetBtn.hidden)) {
      searchInput.focus({ preventScroll: true });
    }

    for (const tab of tabs) {
      const active = (tab.dataset.creatorTab === 'favorites') === favoritesOnly;
      tab.classList.toggle('on', active);
      tab.setAttribute('aria-selected', String(active));
      tab.tabIndex = active ? 0 : -1;
    }

    for (const el of filterSelects) {
      el.closest('label')?.classList.toggle('is-set', Boolean(el.value));
    }

    for (const button of topicButtons) {
      const topic = button.dataset.creatorTopic;
      const active = topic === wantedTopic;
      button.classList.toggle('on', active);
      button.setAttribute('aria-pressed', String(active));
      const counter = button.querySelector('[data-creator-topic-count]');
      if (counter) counter.textContent = String(topic ? (topicCounts.get(topic) || 0) : totalInScope);
    }
  }

  function setTab(name) {
    const nextFavorites = name === 'favorites';
    if (nextFavorites === favoritesOnly) return;
    favoritesOnly = nextFavorites;
    topicSelect.value = '';
    if (mainEl) mainEl.scrollTop = 0;
    render();
  }

  function resetAll({ restoreFocus = false } = {}) {
    searchInput.value = '';
    for (const el of filterSelects) el.value = '';
    sortSelect.value = 'followers';
    if (mainEl) mainEl.scrollTop = 0;
    render({ reorder: true });
    if (restoreFocus && document.activeElement !== searchInput) searchInput.focus({ preventScroll: true });
  }

  for (const tab of tabs) {
    tab.addEventListener('click', () => {
      setTab(tab.dataset.creatorTab);
      tab.focus({ preventScroll: true });
    });
    tab.addEventListener('keydown', event => {
      if (!['ArrowRight', 'ArrowLeft', 'Home', 'End'].includes(event.key)) return;
      event.preventDefault();
      const at = tabs.indexOf(tab);
      const next = event.key === 'End' ? tabs.at(-1) : event.key === 'Home' ? tabs[0]
        : tabs[(at + (event.key === 'ArrowRight' ? 1 : tabs.length - 1)) % tabs.length];
      setTab(next.dataset.creatorTab);
      next.focus({ preventScroll: true });
    });
  }

  for (const button of topicButtons) {
    button.addEventListener('click', () => {
      topicSelect.value = button.dataset.creatorTopic;
      if (mainEl) mainEl.scrollTop = 0;
      render();
    });
  }

  for (const el of filterSelects) el.addEventListener('change', () => render());
  sortSelect.addEventListener('change', () => render({ reorder: true }));
  searchInput.addEventListener('input', () => {
    clearTimeout(searchTimer);
    searchTimer = setTimeout(() => render(), 80);
  });
  resetBtn.addEventListener('click', () => resetAll());
  emptyResetBtn.addEventListener('click', () => resetAll({ restoreFocus: true }));

  window.addEventListener('native-favorites', event => {
    favorites = new Set(Array.isArray(event.detail) ? event.detail : []);
    render();
  });

  // Standalone browser preview/tests without Tauri IPC keep Favorites interactive locally.
  if (!window.__TAURI__) {
    window.addEventListener('native-favorite-request', event => {
      const next = new Set(favorites);
      if (event.detail?.favorite) next.add(event.detail.id);
      else next.delete(event.detail?.id);
      window.dispatchEvent(new CustomEvent('native-favorites', { detail: [...next] }));
    });
  }

  render({ reorder: true });
})();
