(() => {
  const panel = document.querySelector('[data-explain-panel]');
  if (!panel) return;
  const data = JSON.parse(panel.querySelector('[data-explain-data]').textContent);
  const lang = document.documentElement.lang === 'en' ? 'en' : 'it';
  const words = lang === 'en' ? {
    ready: 'Explanation ready', logic: 'Logic', code: 'Code', design: 'Design system',
    faq: 'Frequently asked questions', back: 'Back to the list', source: 'Source', license: 'License',
    release: 'Release', count: n => `${n} explanations ready`, pendingCount: n => `${n} not yet explained`,
    emptySection: 'No explanation for this part yet.', shown: (a, b) => `${a} of ${b}`,
  } : {
    ready: 'Spiegazione pronta', logic: 'Logica', code: 'Codice', design: 'Design system',
    faq: 'Domande frequenti', back: "Torna all'elenco", source: 'Fonte', license: 'Licenza',
    release: 'Release', count: n => `${n} spiegazioni pronte`, pendingCount: n => `${n} non ancora spiegate`,
    emptySection: 'Nessuna spiegazione per questa parte.', shown: (a, b) => `${a} di ${b}`,
  };
  let level = 'base';
  let current = null;
  let lastButton = null;
  const grid = panel.querySelector('[data-explain-grid]');
  const pendingList = panel.querySelector('[data-explain-pending]');
  const detail = panel.querySelector('[data-explain-detail]');
  const listWrap = panel.querySelector('[data-explain-list-wrap]');
  const search = panel.querySelector('[data-explain-search]');
  const empty = panel.querySelector('[data-explain-empty]');
  const count = panel.querySelector('[data-explain-count]');

  const matches = (name, query) => name.toLowerCase().includes(query.trim().toLowerCase());

  function renderLists() {
    const query = search.value || '';
    grid.replaceChildren();
    let shown = 0;
    for (const entry of data.explained) {
      if (!matches(entry.name, query)) continue;
      shown += 1;
      const button = document.createElement('button');
      button.type = 'button';
      button.className = 'explain-card';
      button.dataset.explainApp = entry.id;
      const name = document.createElement('strong');
      name.textContent = entry.name;
      const meta = document.createElement('span');
      meta.textContent = `${entry.release} · ${words.ready}`;
      button.append(name, meta);
      button.addEventListener('click', () => openDetail(entry, button));
      grid.append(button);
    }
    empty.hidden = shown > 0;
    pendingList.replaceChildren();
    let pendingShown = 0;
    for (const entry of data.pending) {
      if (!matches(entry.name, query)) continue;
      pendingShown += 1;
      const item = document.createElement('li');
      item.textContent = entry.name;
      pendingList.append(item);
    }
    panel.querySelector('[data-explain-pending-empty]').hidden = pendingShown > 0;
    count.textContent = query.trim()
      ? `${words.shown(shown, data.explained.length)} · ${words.shown(pendingShown, data.pending.length)}`
      : `${words.count(data.explained.length)} · ${words.pendingCount(data.pending.length)}`;
  }

  function sectionBlock(title, claims, noneText) {
    const section = document.createElement('section');
    section.className = 'explain-block';
    const heading = document.createElement('h3');
    heading.textContent = title;
    section.append(heading);
    if (!claims.length) {
      const p = document.createElement('p');
      p.textContent = noneText || words.emptySection;
      section.append(p);
      return section;
    }
    const list = document.createElement('ol');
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
          if (cite.startsWith('https://')) {
            const link = document.createElement('a');
            link.href = cite;
            link.target = '_blank';
            link.rel = 'noopener noreferrer';
            link.textContent = cite;
            cites.append(link);
          } else cites.append(cite);
        });
        item.append(cites);
      }
      list.append(item);
    }
    section.append(list);
    return section;
  }

  function openDetail(entry, button, moveFocus = true) {
    current = entry;
    lastButton = button || lastButton;
    detail.replaceChildren();
    const back = document.createElement('button');
    back.type = 'button';
    back.className = 'btn';
    back.textContent = words.back;
    back.addEventListener('click', closeDetail);
    const title = document.createElement('h2');
    title.tabIndex = -1;
    title.textContent = entry.name;
    detail.append(back, title);
    detail.append(sectionBlock(words.logic, entry.sections.logic[level], null));
    detail.append(sectionBlock(words.code, entry.sections.code[level], null));
    detail.append(sectionBlock(words.design, entry.sections.design[level], entry.design_none));
    if (level === 'base' && entry.faq.length) {
      const faq = document.createElement('section');
      faq.className = 'explain-block';
      const heading = document.createElement('h3');
      heading.textContent = words.faq;
      faq.append(heading);
      for (const item of entry.faq) {
        const q = document.createElement('p');
        const strong = document.createElement('strong');
        strong.textContent = item.q;
        q.append(strong);
        const a = document.createElement('p');
        a.textContent = item.a;
        faq.append(q, a);
      }
      detail.append(faq);
    }
    const footer = document.createElement('p');
    footer.className = 'explain-source';
    const link = document.createElement('a');
    link.href = entry.repo;
    link.target = '_blank';
    link.rel = 'noopener noreferrer';
    link.textContent = entry.repo;
    footer.append(`${words.source}: `, link, ` · ${words.license}: ${entry.license} · ${words.release}: ${entry.release} · ${entry.generated_at}`);
    detail.append(footer);
    listWrap.hidden = true;
    detail.hidden = false;
    if (moveFocus) title.focus({ preventScroll: true });
  }

  function closeDetail() {
    detail.hidden = true;
    listWrap.hidden = false;
    current = null;
    if (lastButton?.isConnected) lastButton.focus({ preventScroll: true });
    else search.focus({ preventScroll: true });
  }

  for (const button of panel.querySelectorAll('[data-explain-level]')) {
    button.addEventListener('click', () => {
      level = button.dataset.explainLevel;
      for (const other of panel.querySelectorAll('[data-explain-level]')) {
        const active = other === button;
        other.classList.toggle('on', active);
        other.setAttribute('aria-pressed', active);
      }
      if (current) openDetail(current, lastButton, false);
    });
  }
  search.addEventListener('input', renderLists);
  renderLists();
})();
