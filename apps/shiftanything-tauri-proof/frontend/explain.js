(() => {
  const panel = document.querySelector('[data-explain-panel]');
  if (!panel) return;
  const data = JSON.parse(panel.querySelector('[data-explain-data]').textContent);
  const lang = document.documentElement.lang === 'en' ? 'en' : 'it';
  const words = lang === 'en' ? {
    ready: 'Explanation ready', readyShort: 'Ready', open: 'Open explanation',
    logic: 'Logic', code: 'Code', design: 'Design system', faq: 'Frequently asked questions',
    faqTag: 'FAQ', back: 'Back to the list', source: 'Source', license: 'License',
    release: 'Release', updated: 'Updated', signed: 'Signed with the catalog',
    github: 'GitHub', repo: 'Code', notStated: 'Not stated',
    base: 'Basic · non-technical', advanced: 'Advanced · technical',
    count: n => `${n} explanations ready`, pendingCount: n => `${n} not yet explained`,
    emptySection: 'No explanation for this part yet.', shown: (a, b) => `${a} of ${b}`,
  } : {
    ready: 'Spiegazione pronta', readyShort: 'Pronta', open: 'Apri spiegazione',
    logic: 'Logica', code: 'Codice', design: 'Design system', faq: 'Domande frequenti',
    faqTag: 'FAQ', back: "Torna all'elenco", source: 'Fonte', license: 'Licenza',
    release: 'Release', updated: 'Aggiornata', signed: 'Firmata con il catalogo',
    github: 'GitHub', repo: 'Codice', notStated: 'Non indicata',
    base: 'Base · non tecnico', advanced: 'Avanzato · tecnico',
    count: n => `${n} spiegazioni pronte`, pendingCount: n => `${n} non ancora spiegate`,
    emptySection: 'Nessuna spiegazione per questa parte.', shown: (a, b) => `${a} di ${b}`,
  };

  let level = 'base';
  let scope = 'all';
  let category = '';
  let sortBy = 'name';
  let current = null;
  let lastButton = null;

  const mainEl = panel.querySelector('[data-explain-main]');
  const grid = panel.querySelector('[data-explain-grid]');
  const pendingList = panel.querySelector('[data-explain-pending]');
  const pendingWrap = panel.querySelector('[data-explain-pending-wrap]');
  const detail = panel.querySelector('[data-explain-detail]');
  const listWrap = panel.querySelector('[data-explain-list-wrap]');
  const filtersBar = panel.querySelector('[data-explain-filters]');
  const search = panel.querySelector('[data-explain-search]');
  const empty = panel.querySelector('[data-explain-empty]');
  const pendingEmpty = panel.querySelector('[data-explain-pending-empty]');
  const count = panel.querySelector('[data-explain-count]');
  const readyBadge = panel.querySelector('[data-explain-ready-badge]');
  const pendingBadge = panel.querySelector('[data-explain-pending-badge]');
  const categorySelect = panel.querySelector('[data-explain-filter="category"]');
  const sortSelect = panel.querySelector('[data-explain-filter="sort"]');
  const resetButton = panel.querySelector('[data-explain-reset]');
  const categoryButtons = [...panel.querySelectorAll('[data-explain-category]')];
  const levelButtons = [...panel.querySelectorAll('[data-explain-level]')];
  const scopeButtons = [...panel.querySelectorAll('[data-explain-scope]')];
  const groups = [...panel.querySelectorAll('.explain-group')];
  const titleText = panel.querySelector('[data-explain-title]');
  const defaultTitle = titleText ? titleText.textContent : 'Explain';
  const fmt = window.shiftFormat;

  const https = url => typeof url === 'string' && url.startsWith('https://');
  const initials = name => {
    const parts = String(name || '').trim().split(/\s+/).filter(Boolean);
    if (parts.length >= 2) return (parts[0][0] + parts[1][0]).toUpperCase();
    return String(name || '?').trim().slice(0, 2).toUpperCase();
  };

  function makeFallback(name, large) {
    const span = document.createElement('span');
    span.className = `icoapp logo-fallback${large ? ' large' : ''}`;
    span.setAttribute('aria-hidden', 'true');
    span.textContent = initials(name);
    return span;
  }

  function makeIcon(entry, large = false) {
    if (typeof entry.logo === 'string' && entry.logo.startsWith('media/')) {
      const img = document.createElement('img');
      img.className = `icoapp product-icon${large ? ' large' : ''}`;
      img.src = entry.logo;
      img.alt = '';
      img.loading = large ? 'eager' : 'lazy';
      img.addEventListener('error', () => img.replaceWith(makeFallback(entry.name, large)), { once: true });
      return img;
    }
    return makeFallback(entry.name, large);
  }

  function formatStars(value) {
    if (typeof value !== 'number' || value <= 0) return '';
    if (fmt && typeof fmt.count === 'function') return `★ ${fmt.count(value, lang)}`;
    return `★ ${value.toLocaleString(lang)}`;
  }

  function externalLink(className, href, text, title) {
    if (!https(href)) return null;
    const link = document.createElement('a');
    link.className = className;
    link.href = href;
    link.target = '_blank';
    link.rel = 'noopener noreferrer';
    link.textContent = text;
    if (title) link.title = title;
    return link;
  }

  const matchesQuery = (entry, query) => {
    const needle = query.trim().toLowerCase();
    if (!needle) return true;
    const hay = [entry.name, entry.author, entry.repo, entry.category_label].filter(Boolean).join(' ').toLowerCase();
    return hay.includes(needle);
  };

  function summaryText(entry) {
    const claims = entry.sections?.logic?.[level] || [];
    return claims.length ? claims[0].t : (entry.description || words.emptySection);
  }

  function sortEntries(entries) {
    const list = [...entries];
    if (sortBy === 'stars') {
      list.sort((a, b) => (b.stars || -1) - (a.stars || -1) || a.name.localeCompare(b.name));
    } else if (sortBy === 'recent') {
      list.sort((a, b) => String(b.generated_at || '').localeCompare(String(a.generated_at || '')) || a.name.localeCompare(b.name));
    } else {
      list.sort((a, b) => a.name.localeCompare(b.name));
    }
    return list;
  }

  function renderCard(entry) {
    const cell = document.createElement('div');
    cell.className = 'cell';

    const head = document.createElement('div');
    head.className = 'card-head';
    head.append(makeIcon(entry, false));

    const mid = document.createElement('div');
    mid.className = 'c-mid';
    const info = document.createElement('div');
    const nameEl = document.createElement('div');
    nameEl.className = 'c-name';
    nameEl.title = entry.name;
    nameEl.textContent = entry.name;

    const byline = document.createElement('div');
    byline.className = 'byline-meta';
    if (entry.author) {
      const author = document.createElement('span');
      author.textContent = entry.author;
      byline.append(author);
    }
    const starText = formatStars(entry.stars);
    if (starText) {
      const starNode = externalLink('star-count', entry.stars_url, starText, entry.stars_date ? `${starText} · ${entry.stars_date}` : starText);
      if (starNode) byline.append(starNode);
    }
    const repoLink = externalLink('source-link', entry.repo, entry.repo?.startsWith('https://github.com/') ? words.github : words.repo);
    if (repoLink) byline.append(repoLink);

    const tag = document.createElement('div');
    tag.className = 'c-tag';
    const tagParts = [entry.category_label, entry.description].filter(Boolean);
    tag.textContent = tagParts.join(' · ');

    info.append(nameEl, byline, tag);
    mid.append(info);
    head.append(mid);

    const summary = document.createElement('div');
    summary.className = 'preview-shot explain-summary';
    const summaryP = document.createElement('p');
    summaryP.textContent = summaryText(entry);
    summary.append(summaryP);

    const badges = document.createElement('div');
    badges.className = 'badges';
    const readyBdg = document.createElement('span');
    readyBdg.className = 'bdg ok';
    readyBdg.textContent = words.ready;
    badges.append(readyBdg);
    if (entry.license) {
      const licBdg = document.createElement('span');
      licBdg.className = 'bdg';
      licBdg.textContent = entry.license;
      badges.append(licBdg);
    }
    if (entry.faq?.length) {
      const faqBdg = document.createElement('span');
      faqBdg.className = 'bdg acc';
      faqBdg.textContent = words.faqTag;
      badges.append(faqBdg);
    }

    const meta = document.createElement('div');
    meta.className = 'release-meta';
    const relCol = document.createElement('div');
    const relLabel = document.createElement('div');
    relLabel.textContent = words.release;
    const relVal = document.createElement('div');
    relVal.textContent = entry.release || words.notStated;
    relCol.append(relLabel, relVal);
    const updCol = document.createElement('div');
    const updLabel = document.createElement('div');
    updLabel.textContent = words.updated;
    const updVal = document.createElement('div');
    updVal.textContent = entry.generated_at || words.notStated;
    updCol.append(updLabel, updVal);
    meta.append(relCol, updCol);

    const acts = document.createElement('div');
    acts.className = 'c-acts';
    const openBtn = document.createElement('button');
    openBtn.type = 'button';
    openBtn.className = 'btn solid';
    openBtn.dataset.explainApp = entry.id;
    openBtn.textContent = words.open;
    openBtn.setAttribute('aria-label', `${words.open} · ${entry.name}`);
    openBtn.addEventListener('click', () => openDetail(entry, openBtn));
    acts.append(openBtn);
    const srcBtn = externalLink('btn', entry.repo, entry.repo?.startsWith('https://github.com/') ? words.github : words.source);
    if (srcBtn) acts.append(srcBtn);

    cell.append(head, summary, badges, meta, acts);
    return cell;
  }

  function syncControls(countsByCat, totalMatching) {
    if (categorySelect) {
      categorySelect.value = category;
      categorySelect.closest('label')?.classList.toggle('is-set', Boolean(category));
    }
    if (sortSelect) {
      sortSelect.value = sortBy;
      sortSelect.closest('label')?.classList.toggle('is-set', sortBy !== 'name');
    }
    for (const btn of scopeButtons) {
      const active = btn.dataset.explainScope === scope;
      btn.classList.toggle('on', active);
      btn.setAttribute('aria-pressed', String(active));
    }
    for (const btn of categoryButtons) {
      const key = btn.dataset.explainCategory;
      const active = key === category;
      btn.classList.toggle('on', active);
      btn.setAttribute('aria-pressed', String(active));
      const badge = btn.querySelector('[data-explain-cat-count]');
      if (badge) badge.textContent = String(key ? (countsByCat.get(key) || 0) : totalMatching);
      if (key) btn.hidden = (countsByCat.get(key) || 0) === 0 && !active;
    }
    for (const group of groups) {
      group.hidden = ![...group.querySelectorAll('button.cat')].some(b => !b.hidden);
      if (category && group.querySelector(`button.cat[data-explain-category="${CSS.escape(category)}"]`)) {
        group.open = true;
      }
    }
    if (titleText) {
      const activeOption = category && categorySelect
        ? [...categorySelect.options].find(opt => opt.value === category)
        : null;
      titleText.textContent = activeOption ? `${defaultTitle} · ${activeOption.textContent}` : defaultTitle;
    }
  }

  function renderLists() {
    const query = search.value || '';
    const inScope = data.explained.filter(entry =>
      matchesQuery(entry, query) && (scope === 'all' || (entry.faq && entry.faq.length > 0))
    );
    const countsByCat = new Map();
    for (const entry of inScope) {
      countsByCat.set(entry.category, (countsByCat.get(entry.category) || 0) + 1);
    }
    const visibleExplained = sortEntries(
      category ? inScope.filter(entry => entry.category === category) : inScope
    );

    grid.replaceChildren(...visibleExplained.map(renderCard));
    empty.hidden = visibleExplained.length > 0;
    if (readyBadge) readyBadge.textContent = String(visibleExplained.length);

    // Le app non ancora spiegate non hanno FAQ: con «Con FAQ» l'elenco resta vuoto, come il contatore.
    const visiblePending = data.pending.filter(entry =>
      scope === 'all' && matchesQuery(entry, query) && (!category || entry.category === category)
    );
    pendingList.replaceChildren();
    for (const entry of visiblePending) {
      const item = document.createElement('li');
      const nameSpan = document.createElement('span');
      nameSpan.className = 'explain-pending-name';
      nameSpan.textContent = entry.name;
      item.append(nameSpan);
      if (entry.category_label) {
        const catBdg = document.createElement('span');
        catBdg.className = 'bdg';
        catBdg.textContent = entry.category_label;
        item.append(catBdg);
      }
      pendingList.append(item);
    }
    pendingEmpty.hidden = visiblePending.length > 0;
    if (pendingBadge) pendingBadge.textContent = String(visiblePending.length);

    const filtered = Boolean(query.trim() || category || scope !== 'all');
    count.textContent = filtered
      ? `${words.shown(visibleExplained.length, data.explained.length)} · ${words.shown(visiblePending.length, data.pending.length)}`
      : `${words.count(data.explained.length)} · ${words.pendingCount(data.pending.length)}`;

    syncControls(countsByCat, inScope.length);
  }

  function sectionBlock(title, claims, noneText) {
    const box = document.createElement('div');
    box.className = 'card explain-block';
    const heading = document.createElement('h3');
    heading.textContent = title;
    box.append(heading);
    if (!claims.length) {
      const p = document.createElement('p');
      p.className = 'explain-block-empty';
      p.textContent = noneText || words.emptySection;
      box.append(p);
      return box;
    }
    const list = document.createElement('ol');
    list.className = 'explain-steps';
    for (const claim of claims) {
      const item = document.createElement('li');
      const text = document.createElement('p');
      text.textContent = claim.t;
      item.append(text);
      if (claim.c.length) {
        const cites = document.createElement('p');
        cites.className = 'explain-cites mono';
        claim.c.forEach((cite, index) => {
          if (index) cites.append(' · ');
          if (https(cite)) {
            const link = document.createElement('a');
            link.href = cite;
            link.target = '_blank';
            link.rel = 'noopener noreferrer';
            link.textContent = cite;
            cites.append(link);
          } else {
            cites.append(cite);
          }
        });
        item.append(cites);
      }
      list.append(item);
    }
    box.append(list);
    return box;
  }

  function makeFact(label, valueNode) {
    const col = document.createElement('div');
    const h = document.createElement('div');
    h.className = 'h mono dim';
    h.textContent = label;
    const v = document.createElement('div');
    if (typeof valueNode === 'string') v.textContent = valueNode;
    else if (valueNode) v.append(valueNode);
    col.append(h, v);
    return col;
  }

  function openDetail(entry, button, moveFocus = true) {
    current = entry;
    lastButton = button || lastButton;
    detail.replaceChildren();

    const toolbar = document.createElement('div');
    toolbar.className = 'detail-toolbar';
    const back = document.createElement('button');
    back.type = 'button';
    back.className = 'btn';
    back.textContent = words.back;
    back.addEventListener('click', () => closeDetail(true));
    const levelBdg = document.createElement('span');
    levelBdg.className = 'bdg acc';
    levelBdg.textContent = level === 'advanced' ? words.advanced : words.base;
    toolbar.append(back, levelBdg);

    const head = document.createElement('div');
    head.className = 'detail-head';
    head.append(makeIcon(entry, true));
    const copy = document.createElement('div');
    copy.className = 'detail-head-copy';
    const title = document.createElement('h2');
    title.tabIndex = -1;
    title.textContent = entry.name;
    copy.append(title);

    const byline = document.createElement('div');
    byline.className = 'byline-meta';
    const leadParts = [entry.author, entry.category_label].filter(Boolean);
    if (leadParts.length) {
      const lead = document.createElement('span');
      lead.textContent = leadParts.join(' · ');
      byline.append(lead);
    }
    const starText = formatStars(entry.stars);
    if (starText) {
      const starNode = externalLink('star-count', entry.stars_url, starText);
      if (starNode) byline.append(starNode);
    }
    copy.append(byline);
    if (entry.description) {
      const desc = document.createElement('p');
      desc.className = 'dim';
      desc.textContent = entry.description;
      copy.append(desc);
    }
    head.append(copy);

    const badges = document.createElement('div');
    badges.className = 'badges';
    const readyBdg = document.createElement('span');
    readyBdg.className = 'bdg ok';
    readyBdg.textContent = words.ready;
    badges.append(readyBdg);
    if (entry.license) {
      const licBdg = document.createElement('span');
      licBdg.className = 'bdg';
      licBdg.textContent = entry.license;
      badges.append(licBdg);
    }
    if (entry.release) {
      const relBdg = document.createElement('span');
      relBdg.className = 'bdg acc';
      relBdg.textContent = entry.release;
      badges.append(relBdg);
    }
    head.append(badges);

    const facts = document.createElement('div');
    facts.className = 'detail-facts';
    const repoFactLink = externalLink('source-link', entry.repo, entry.repo?.replace(/^https?:\/\//, '') || words.notStated);
    facts.append(
      makeFact(words.source, repoFactLink || words.notStated),
      makeFact(words.license, entry.license || words.notStated),
      makeFact(words.release, entry.release || words.notStated),
      makeFact(words.updated, entry.generated_at || words.notStated),
    );

    const body = document.createElement('div');
    body.className = 'explain-detail-body';
    body.append(sectionBlock(words.logic, entry.sections.logic[level], null));

    const pair = document.createElement('div');
    pair.className = 'explain-detail-pair';
    pair.append(
      sectionBlock(words.code, entry.sections.code[level], null),
      sectionBlock(words.design, entry.sections.design[level], entry.design_none),
    );
    body.append(pair);

    if (level === 'base' && entry.faq.length) {
      const faq = document.createElement('div');
      faq.className = 'card explain-block';
      const heading = document.createElement('h3');
      heading.textContent = words.faq;
      faq.append(heading);
      const list = document.createElement('div');
      list.className = 'explain-faq-list';
      for (const item of entry.faq) {
        const card = document.createElement('div');
        card.className = 'explain-faq-item';
        const q = document.createElement('p');
        const strong = document.createElement('strong');
        strong.textContent = item.q;
        q.append(strong);
        const a = document.createElement('p');
        a.textContent = item.a;
        card.append(q, a);
        list.append(card);
      }
      faq.append(list);
      body.append(faq);
    }

    const footer = document.createElement('p');
    footer.className = 'explain-source';
    const link = externalLink('source-link', entry.repo, entry.repo);
    footer.append(`${words.source}: `);
    if (link) footer.append(link);
    else footer.append(entry.repo || words.notStated);
    footer.append(` · ${words.license}: ${entry.license || words.notStated} · ${words.release}: ${entry.release || words.notStated} · ${entry.generated_at || words.notStated} · ${words.signed}`);
    body.append(footer);

    detail.append(toolbar, head, facts, body);
    listWrap.hidden = true;
    if (filtersBar) filtersBar.hidden = true;
    if (pendingWrap) pendingWrap.hidden = true;
    detail.hidden = false;
    if (mainEl) mainEl.scrollTop = 0;
    if (moveFocus) title.focus({ preventScroll: true });
  }

  function closeDetail(restoreFocus = true) {
    if (detail.hidden) return;
    detail.hidden = true;
    listWrap.hidden = false;
    if (filtersBar) filtersBar.hidden = false;
    if (pendingWrap) pendingWrap.hidden = false;
    current = null;
    if (restoreFocus) {
      if (lastButton?.isConnected) lastButton.focus({ preventScroll: true });
      else search.focus({ preventScroll: true });
    }
  }

  function setLevel(next) {
    level = next;
    for (const other of levelButtons) {
      const active = other.dataset.explainLevel === level;
      other.classList.toggle('on', active);
      other.setAttribute('aria-pressed', String(active));
    }
    if (current) openDetail(current, lastButton, false);
    else renderLists();
  }

  function wireArrows(buttons, activate) {
    for (const button of buttons) {
      button.addEventListener('keydown', event => {
        const at = buttons.indexOf(button);
        const next = {
          ArrowRight: buttons[(at + 1) % buttons.length],
          ArrowLeft: buttons[(at + buttons.length - 1) % buttons.length],
          Home: buttons[0],
          End: buttons.at(-1),
        }[event.key];
        if (!next) return;
        event.preventDefault();
        next.focus();
        activate(next);
      });
    }
  }

  for (const button of levelButtons) {
    button.addEventListener('click', () => setLevel(button.dataset.explainLevel));
  }
  wireArrows(levelButtons, btn => setLevel(btn.dataset.explainLevel));

  for (const button of scopeButtons) {
    button.addEventListener('click', () => {
      scope = button.dataset.explainScope;
      closeDetail(false);
      renderLists();
    });
  }
  wireArrows(scopeButtons, btn => {
    scope = btn.dataset.explainScope;
    closeDetail(false);
    renderLists();
  });

  for (const button of categoryButtons) {
    button.addEventListener('click', () => {
      category = button.dataset.explainCategory;
      closeDetail(false);
      renderLists();
    });
  }

  categorySelect?.addEventListener('change', () => {
    category = categorySelect.value;
    closeDetail(false);
    renderLists();
  });

  sortSelect?.addEventListener('change', () => {
    sortBy = sortSelect.value;
    renderLists();
  });

  resetButton?.addEventListener('click', () => {
    search.value = '';
    category = '';
    scope = 'all';
    sortBy = 'name';
    closeDetail(false);
    renderLists();
  });

  panel.addEventListener('click', event => {
    if (event.target.closest('[aria-disabled="true"]')) event.preventDefault();
  });

  panel.querySelector('[data-explain-go-prompticraft]')?.addEventListener('click', () => {
    document.querySelector('[data-section-tab="prompticraft"]')?.click();
  });

  document.addEventListener('keydown', event => {
    if (event.key === 'Escape' && !panel.hidden && !detail.hidden) {
      event.preventDefault();
      closeDetail(true);
    }
  });

  search.addEventListener('input', () => {
    closeDetail(false);
    renderLists();
  });

  renderLists();
})();
