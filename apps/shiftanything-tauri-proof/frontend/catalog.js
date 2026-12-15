(() => {
  const catalog = document.querySelector('[data-catalog]');
  let favorites = new Set();
  const detail = document.querySelector('.catalog-detail');
  const detailContent = detail?.querySelector('[data-app-content]');
  function updateHearts() {
    for (const heart of document.querySelectorAll('[data-favorite-app]')) {
      const active=favorites.has(heart.dataset.favoriteApp);
      heart.setAttribute('aria-pressed',active);
      const name=heart.getAttribute('aria-label').split(' · ').slice(1).join(' · ');
      const label=document.documentElement.lang==='it' ? (active?'Rimuovi dai preferiti':'Salva nei preferiti') : (active?'Remove from favorites':'Save to favorites');
      heart.setAttribute('aria-label',label+' · '+name);
      heart.title=label+' · '+name;
    }
  }
  document.addEventListener('error', event => {
    const img = event.target;
    if (!(img instanceof HTMLImageElement)) return;
    if (img.dataset.mediaOrigin) {
      const origin = img.dataset.mediaOrigin;
      delete img.dataset.mediaOrigin;
      img.src = origin;
      return;
    }
    const preview = img.closest('[data-preview-error]');
    if (preview) preview.classList.add('preview-error');
    else if (img.matches('.thumbs img')) img.classList.add('media-failed');
    else if (img.matches('.product-icon')) {
      const name = img.closest('.cell,.catalog-row,.detail-head')?.querySelector('.c-name,strong,h1')?.textContent;
      if (!name) return;
      const fallback = document.createElement('span');
      fallback.className = img.className + ' logo-fallback';
      fallback.setAttribute('aria-hidden', 'true');
      fallback.textContent = [...name.trim()].slice(0, 2).join('').toUpperCase();
      img.replaceWith(fallback);
    }
  }, true);
  updateHearts();
  if (detail) {
    const app = detail.closest('.app');
    const toolbar = app.querySelector('.bar');
    const back = toolbar.querySelector('[data-close-detail]');
    const language = document.documentElement.lang === 'it' ? 'it' : 'en';
    const appDetails = import('./app-details.js').then(module => module.default, () => null);
    let origin;

    function renderCapabilities(id) {
      const description = detailContent.querySelector('.detail-description');
      const sidebar = detailContent.querySelector('.deets');
      if (!description || !sidebar) return;

      const section = document.createElement('section');
      section.className = 'card detail-capabilities';
      section.setAttribute('aria-labelledby', 'detail-capabilities-heading');
      const heading = document.createElement('h2');
      heading.id = 'detail-capabilities-heading';
      heading.className = 'h';
      heading.textContent = language === 'it' ? 'Cosa puoi fare' : 'What you can do';
      section.append(heading, description);
      sidebar.prepend(section);

      appDetails.then(entries => {
        if (!section.isConnected || !entries || !Object.hasOwn(entries, id)) return;
        const list = document.createElement('ul');
        for (const feature of entries[id][language]) {
          const item = document.createElement('li');
          item.textContent = feature;
          list.append(item);
        }
        section.append(list);
      });
    }

    function closeDetail(restoreFocus) {
      if (detail.hidden) return;
      detail.hidden = back.hidden = true;
      app.removeAttribute('data-detail-active');
      detailContent.replaceChildren();

      const {button, surface, scrollTop} = origin;
      origin = undefined;
      if (surface) surface.scrollTop = scrollTop;
      if (restoreFocus) {
        const replacement = !button.isConnected
          ? surface?.querySelector(`[data-app-detail="${CSS.escape(button.dataset.appDetail)}"]`) : button;
        const target = replacement?.getClientRects().length && !replacement.disabled
          ? replacement : toolbar.querySelector('.seg [aria-pressed="true"]');
        target?.focus({preventScroll:true});
      }
    }

    back.addEventListener('click', () => closeDetail(true));
    toolbar.addEventListener('click', event => {
      if (event.target.closest('.seg > button, [data-view="manage"]') && !event.target.closest('[aria-disabled="true"]')) closeDetail(false);
    }, true);
    document.addEventListener('keydown', event => {
      if (event.key !== 'Escape' || event.defaultPrevented || detail.hidden
        || document.querySelector('dialog[open]')) return;
      event.preventDefault();
      closeDetail(true);
    });
    // The detail templates come in lots when a detail opens (#704): a missing or failed one is said in the detail, the grid stays.
    const detailProblem = {
      it: {title: 'Scheda non disponibile', missing: 'Questa scheda non è nell’elenco.', failed: 'Non siamo riusciti a caricare la scheda. Torna indietro e riprova.'},
      en: {title: 'Details unavailable', missing: 'This app is not in the list.', failed: 'The details could not be loaded. Go back and try again.'},
    }[language];
    function problemContent(kind) {
      const wrap = document.createElement('div');
      wrap.className = 'detail-wrap';
      const heading = document.createElement('h1');
      heading.textContent = detailProblem.title;
      const text = document.createElement('p');
      text.setAttribute('role', 'alert');
      text.textContent = detailProblem[kind] ?? detailProblem.missing;
      wrap.append(heading, text);
      return wrap;
    }
    let opening = 0;
    document.addEventListener('click', async event => {
      const button = event.target.closest('[data-app-detail]');
      if (!button) return;
      const id = button.dataset.appDetail;
      const mine = ++opening;
      let template = document.getElementById(`app-detail-${id}`);
      let problem = '';
      if (!template) {
        try {
          template = await window.shiftDetails?.template(id);
        } catch (error) {
          problem = 'failed';
          console.warn('Detail not loaded', error);
        }
        if (!template && !problem) problem = 'missing';
        if (mine !== opening) return;
      }
      const surface = button.closest('main');
      origin = {button, surface, scrollTop:surface?.scrollTop ?? 0};
      detailContent.replaceChildren(template ? template.content.cloneNode(true) : problemContent(problem));
      if (template) {
        renderCapabilities(id);
        updateHearts();
      }
      detail.hidden = back.hidden = false;
      app.setAttribute('data-detail-active', '');
      detail.scrollTop = 0;
      const title = detailContent.querySelector('h1');
      title.tabIndex = -1;
      title.focus({preventScroll:true});
      if (template) document.dispatchEvent(new Event('app-detail-open'));
    });
    detail.addEventListener('click', event => {
      const shot = event.target.closest('[data-shot]');
      if (!shot) return;
      const preview = detailContent.querySelector('.detail-shot');
      const img = preview.querySelector('img');
      preview.classList.remove('preview-error');
      if (shot.dataset.shot !== shot.dataset.shotOrigin) img.dataset.mediaOrigin = shot.dataset.shotOrigin;
      else delete img.dataset.mediaOrigin;
      img.src = shot.dataset.shot;
      for (const item of detailContent.querySelectorAll('[data-shot]')) item.setAttribute('aria-pressed', item === shot);
    });
  }
  document.addEventListener('click', event => {
    const heart = event.target.closest('[data-favorite-app]');
    if (!heart) return;
    const id = heart.dataset.favoriteApp;
    window.dispatchEvent(new CustomEvent('native-favorite-request',{detail:{id,favorite:!favorites.has(id)}}));
  });
  window.addEventListener('native-favorites',event=>{
    favorites=new Set(event.detail);
    updateHearts();
    if (catalog) catalog.dispatchEvent(new Event('favorites-changed'));
  });
  if (!catalog) return;

  const search = document.querySelector('[data-catalog-search]');
  const select = key => catalog.querySelector(`[data-filter="${key}"]`);
  const provider = select('provider');
  const category = select('category');
  const sort = select('sort');
  const initialLevel = catalog.dataset.level;
  let level = initialLevel;
  const levelButtons = [...catalog.querySelectorAll('[data-catalog-level]')];
  const categoryButtons = [...document.querySelectorAll('[data-catalog-category]')];
  const grid = catalog.querySelector('[data-catalog-grid]');
  const table = catalog.querySelector('[data-catalog-table]');
  const count = catalog.querySelector('[data-result-count]');
  const empty = catalog.querySelector('[data-empty]');
  let emptyFilters = empty.textContent;
  const resetFilters = catalog.querySelector('[data-reset-filters]');
  const title = catalog.querySelector('[data-catalog-title]');
  let catalogTitle = title.textContent;
  const favoritesButton = document.querySelector('[data-favorites-only]');
  const catalogButton = document.querySelector('[data-catalog-home]');
  const initialCategory = category.value;
  let favoritesOnly = catalog.dataset.startFavorites === 'true';
  const groups = [grid, table.querySelector('[data-catalog-rows]')].map(container => ({
    container, elements: [...container.children],
  }));
  const language = document.documentElement.lang;
  const installFilter = document.createElement('button');
  installFilter.type = 'button';
  installFilter.className = 'btn install-filter';
  installFilter.textContent = language === 'it' ? 'Si installano qui' : 'Can be installed here';
  installFilter.setAttribute('aria-pressed', 'false');
  installFilter.disabled = true;
  resetFilters.before(installFilter);
  let installable = new Set();
  let installOnly = false;
  // The App section lists only the apps that have «Install» on the system of the person looking (#642): in the Tauri app the list the launcher
  // offers here (installed ones included); on the web page the list of `installabili.json` for the visitor's system, or for the three systems
  // together when the system is not known. Until a list is known nothing is shown, so no card without «Install» flashes by.
  let nativeBase;
  let staticLists;
  let systemKey;
  const guessSystem = () => {
    const text = `${navigator.userAgentData?.platform || navigator.platform || ''} ${navigator.userAgent || ''}`;
    if (/android/i.test(text)) return undefined;
    if (/win/i.test(text)) return 'windows';
    if (/mac|iphone|ipad/i.test(text)) return 'macos';
    return /linux|x11|cros/i.test(text) ? 'linux' : undefined;
  };
  const hereList = () => {
    if (nativeBase) return nativeBase;
    if (!staticLists) return undefined;
    const key = systemKey ?? guessSystem();
    return key && staticLists[key] ? staticLists[key] : staticLists.all;
  };
  // When the list cannot be read the section says so and offers a retry: an empty page without a reason would look like an empty catalog.
  const listError = document.createElement('div');
  listError.className = 'catalog-empty install-list-error';
  listError.setAttribute('role', 'alert');
  listError.hidden = true;
  const listErrorText = document.createElement('span');
  listErrorText.textContent = language === 'it' ? 'Non riesco a leggere l’elenco delle app che si installano sul tuo sistema.' : 'Could not read the list of apps that install on your system.';
  const listRetry = document.createElement('button');
  listRetry.type = 'button';
  listRetry.className = 'btn';
  listRetry.textContent = language === 'it' ? 'Riprova' : 'Retry';
  listError.append(listErrorText, ' ', listRetry);
  empty.after(listError);
  let listFailed = false;
  function loadInstallableLists() {
    listRetry.disabled = true;
    fetch('installabili.json', {cache: 'no-store'}).then(response => response.ok ? response.json() : Promise.reject(new Error(String(response.status)))).then(file => {
      const systems = Object.fromEntries(Object.entries(file.systems ?? {}).map(([key, ids]) => [key, new Set(ids)]));
      if (!Object.keys(systems).length) throw new Error('empty list');
      staticLists = {...systems, all: new Set(Object.values(systems).flatMap(ids => [...ids]))};
      listFailed = false;
    }).catch(() => { listFailed = true; }).finally(() => {
      listRetry.disabled = false;
      render({ reorder: true });
    });
  }
  listRetry.addEventListener('click', loadInstallableLists);
  loadInstallableLists();
  const compareText = new Intl.Collator(language, { sensitivity: 'base', numeric: true });
  const normalize = text => text.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase();
  // sezioni App · AI · Explain · Creator · Prompticraft (#115) 7bd4dc621c
  const sectionRoot = document.querySelector('.app');
  sectionRoot.dataset.section = 'app';
  const starsMin = select('stars_min');
  const levelAi = select('level_ai');
  const program = select('program');
  const languageAi = select('language_ai');
  const licenseAi = select('license_ai');
  const filterSelects = [provider, category, starsMin, levelAi, program, languageAi, licenseAi];
  const sectionTabs = [...document.querySelectorAll('[data-section-tab]')];
  const soonTabs = [...document.querySelectorAll('[data-section-soon]')];
  const kindButtons = [...document.querySelectorAll('[data-catalog-kind]')];
  const explainButtons = [...document.querySelectorAll('[data-explain]')];
  const announcer = document.querySelector('[data-section-status]');
  const bodyEl = document.querySelector('.app > .body');
  const toolbarEl = document.querySelector('.app > .bar');
  const explainPanel = document.querySelector('[data-explain-panel]');
  const creatorPanel = document.querySelector('[data-creator-panel]');
  const pcPanel = document.querySelector('[data-prompticraft-panel]');
  let section = 'app';
  let kind = 'all';
  let explain = 'beginner';
  const allProviders = [...provider.options];
  const allCategories = [...category.options];
  const allSorts = [...sort.options];
  const allLanguages = [...languageAi.options];
  const allLicenses = [...licenseAi.options];
  const sectionsOf = option => (option.dataset.sections || '').split(' ');
  const headerLabels = [...table.querySelectorAll('.table-labels span')];
  const counter = count.parentElement;
  const allButton = categoryButtons.find(button => !button.dataset.catalogCategory);
  const aiSort = JSON.parse(sort.dataset.aiSort || '{}');
  const sectionText = {
    app: {
      title: title.textContent, placeholder: search.placeholder, empty: empty.textContent,
      emptyFavorites: empty.dataset.emptyFavorites, unit: count.nextSibling.textContent,
      labels: headerLabels.map(label => label.textContent), all: allButton?.firstChild?.textContent,
    },
    ai: {
      title: title.dataset.aiText, placeholder: search.dataset.aiText, empty: empty.dataset.aiEmpty,
      emptyFavorites: empty.dataset.aiEmptyFavorites, unit: ' ' + counter.dataset.aiUnit,
      labels: headerLabels.map(label => label.dataset.aiLabel ?? label.textContent), all: allButton?.dataset.aiAll,
    },
  };
  // Explain, Creator and Prompticraft reuse the App catalog words: their view hides the catalog (#226, #212, #214).
  sectionText.explain = sectionText.app;
  sectionText.creator = sectionText.app;
  sectionText.prompticraft = sectionText.app;
  function announce(text) {
    if (announcer && text) announcer.textContent = text;
  }
  function filterOptions() {
    // Authors, categories and sort orders of the active section only. The browser picks an option by itself when a select is refilled: say «all».
    provider.replaceChildren(...allProviders.filter(option => !option.value || sectionsOf(option).includes(section)));
    category.replaceChildren(...allCategories.filter(option => !option.value || sectionsOf(option).includes(section)));
    languageAi.replaceChildren(...allLanguages.filter(option => !option.value || sectionsOf(option).includes(section)));
    licenseAi.replaceChildren(...allLicenses.filter(option => !option.value || sectionsOf(option).includes(section)));
    provider.selectedIndex = 0;
    category.selectedIndex = 0;
    languageAi.selectedIndex = 0;
    licenseAi.selectedIndex = 0;
    if (section === 'ai') {
      const options = ['stars', 'latest', 'name'].map(value => {
        const option = allSorts.find(candidate => candidate.value === value).cloneNode(true);
        option.textContent = aiSort[value] || option.textContent;
        return option;
      });
      sort.replaceChildren(...options);
    } else sort.replaceChildren(...allSorts);
    sort.value = section === 'ai' ? 'stars' : 'featured';
  }
  function setExplain(next) {
    explain = next;
    for (const button of explainButtons) {
      const active = button.dataset.explain === explain;
      button.classList.toggle('on', active);
      button.setAttribute('aria-pressed', active);
    }
    for (const box of document.querySelectorAll('[data-ai-explain]')) box.firstElementChild.textContent = box.dataset[explain];
    announce(announcer?.dataset[{beginner: 'textPrincipiante', intermediate: 'textIntermedio', expert: 'textEsperto'}[explain]]);
  }
  function moveInSections(event, tab) {
    // Arrows, Home and End move the focus along the section bar (the soon items too: they are focusable and say why they are off).
    const items = [...document.querySelectorAll('.sections .section-tab')];
    const at = items.indexOf(tab);
    const target = {ArrowRight: items[(at + 1) % items.length], ArrowLeft: items[(at + items.length - 1) % items.length], Home: items[0], End: items.at(-1)}[event.key];
    if (!target) return;
    event.preventDefault();
    target.focus();
  }
  function setSection(next) {
    if (next === section || !sectionText[next]) return;
    if (!detail?.hidden) document.querySelector('[data-close-detail]')?.click();
    // From the view of a panel (My apps, SH*FTER, Find apps, Kits) go back to the catalog first: the panel belongs to the App section.
    if (document.querySelector('.body').hidden || catalog.hidden) catalogButton.click();
    section = next;
    const words = sectionText[section];
    sectionRoot.dataset.section = section;
    // A single `aria-current` follows the open section (#226, #212, #214): Explain, Creator and
    // Prompticraft each show their own panel and hide the catalog body.
    const showingExplain = section === 'explain';
    const showingCreator = section === 'creator';
    const showingPrompticraft = section === 'prompticraft';
    const showingPanel = showingExplain || showingCreator || showingPrompticraft;
    if (explainPanel) explainPanel.hidden = !showingExplain;
    if (creatorPanel) creatorPanel.hidden = !showingCreator;
    if (pcPanel) pcPanel.hidden = !showingPrompticraft;
    if (bodyEl) bodyEl.hidden = showingPanel;
    if (toolbarEl) toolbarEl.hidden = showingPanel;
    // footer.status sits after catalog.js in the document, so query it when switching sections (#214, #212).
    const statusLead = document.querySelector('footer.status > span:not([class])');
    const activePanel = showingCreator ? creatorPanel : showingPrompticraft ? pcPanel : null;
    if (statusLead) {
      if (activePanel && activePanel.dataset.status) {
        if (!statusLead.dataset.catalogStatus) statusLead.dataset.catalogStatus = statusLead.textContent;
        statusLead.textContent = activePanel.dataset.status;
      } else if (statusLead.dataset.catalogStatus) {
        statusLead.textContent = statusLead.dataset.catalogStatus;
        delete statusLead.dataset.catalogStatus;
      }
    }
    favoritesOnly = false;
    installOnly = false;
    search.value = provider.value = category.value = starsMin.value = levelAi.value = program.value = languageAi.value = licenseAi.value = '';
    level = initialLevel;
    kind = 'all';
    filterOptions();
    for (const tab of [...sectionTabs, ...soonTabs]) {
      if (tab.dataset.sectionTab === section) tab.setAttribute('aria-current', 'page');
      else tab.removeAttribute('aria-current');
    }
    for (const element of document.querySelectorAll('[data-only-section]')) element.hidden = element.dataset.onlySection !== section;
    if (!showingPanel) {
      catalogTitle = words.title;
      search.placeholder = words.placeholder;
      search.setAttribute('aria-label', words.placeholder);
      emptyFilters = words.empty;
      empty.dataset.emptyFavorites = words.emptyFavorites;
      count.nextSibling.textContent = words.unit;
      headerLabels.forEach((label, position) => { label.textContent = words.labels[position]; });
      if (allButton?.firstChild && words.all) allButton.firstChild.textContent = words.all;
    }
    installFilter.hidden = section === 'ai';
    for (const group of document.querySelectorAll('.category-group')) group.open = section === 'ai';
    const announceKey = section === 'ai' ? 'textAi' : section === 'explain' ? 'textExplain' : section === 'creator' ? 'textCreator' : section === 'prompticraft' ? 'textPrompticraft' : 'textApp';
    announce(announcer?.dataset[announceKey]);
    catalog.scrollTop = 0;
    if (!showingPanel) render({ reorder: true });
  }
  // Le voci del feed Repo firmato entrano nella sezione AI a runtime (0.30.1, `ai-repo.js`): schede, righe
  // e modelli di dettaglio con `data-section="ai"` e `data-kind="repo"`. Un repo che è già una voce AI
  // (stesso `https://github.com/<owner>/<repo>`, senza distinguere maiuscole) non entra: resta la voce AI.
  window.__aiFeedAdd = function(feed) {
    const grid = catalog.querySelector('[data-catalog-grid]');
    const rows = table.querySelector('[data-catalog-rows]');
    for (const item of feed.items) {
      if (document.querySelector(`[data-app="${CSS.escape(item.id)}"]`)) continue;
      grid.append(item.cell); rows.append(item.row); document.body.append(item.template);
      groups[0].elements.push(item.cell); groups[1].elements.push(item.row);
      index.set(item.id, index.size); searchById.set(item.id, item.search);
    }
    const ensureOption = (select, options, value, label) => {
      let found = options.find(option => option.value === value);
      if (!found) {
        found = new Option(label, value); found.dataset.sections = 'ai'; options.push(found);
      } else {
        const parts = new Set((found.dataset.sections || '').split(' ').filter(Boolean));
        parts.add('ai'); found.dataset.sections = [...parts].join(' ');
      }
      if (section === 'ai' && ![...select.options].includes(found)) {
        // Aggiungere un'opzione non deve mai cambiare il filtro attivo: l'append sposta la selezione in alcuni casi.
        const current = select.value;
        select.append(found);
        if (select.value !== current) select.value = current;
      }
    };
    for (const [value, label] of feed.categories) ensureOption(category, allCategories, value, label);
    for (const [value, label] of feed.languages) ensureOption(languageAi, allLanguages, value, label);
    for (const [value, label] of feed.licenses) ensureOption(licenseAi, allLicenses, value, label);
    render({ reorder: true });
  };
  const categories = new Map([...category.options].map(option => [option.value, option.textContent]));
  const index = new Map(groups[0].elements.map((item, position) => [item.dataset.app, position]));
  const searchById = new Map(groups[0].elements.map(({dataset}) => [
    dataset.app, normalize(`${dataset.search} ${categories.get(dataset.category)}`),
  ]));
  let searchTimer;
  const sortBy = {
    featured: (a, b) => index.get(a.app) - index.get(b.app),
    name: (a, b) => compareText.compare(a.name, b.name),
    stars: (a, b) => Number(b.stars) - Number(a.stars),
    latest: (a, b) => b.release.localeCompare(a.release),
  };
  function loadVisibleMedia() {
    const tableActive = !table.hidden;
    const container = groups[Number(tableActive)].container;
    const visible = [...container.children].filter(item => !item.hidden).slice(0, tableActive ? 12 : 6);
    for (const item of visible) {
      for (const img of item.querySelectorAll('img[loading=lazy]')) img.loading = 'eager';
    }
  }

  function render({ reorder = false } = {}) {
    const q = normalize(search.value).trim().split(/\s+/).filter(Boolean);
    const matchesScope = item => {
      const data = item.dataset;
      return (section === 'ai' ? (!levelAi.value || data.level === levelAi.value) && (kind === 'all' || data.kind === kind) && (!languageAi.value || !data.language || data.language === languageAi.value) && (!licenseAi.value || !data.license || data.license === licenseAi.value) : (level === 'all_apps' || data.level === level))
        && (!favoritesOnly || favorites.has(data.app))
        && (!installOnly || installable.has(data.app))
        && (section !== 'app' || (data.section || 'app') !== 'app' || hereList()?.has(data.app))
        && (data.section || 'app') === section
        && (!provider.value || data.provider === provider.value)
        && (!starsMin.value || Number(data.stars) > Number(starsMin.value))
        && (!program.value || (data.programs || '').split(' ').includes(program.value))
        && q.every(word => searchById.get(data.app).includes(word));
    };
    const counts = new Map();
    const matched = new Set();
    let totalInScope = 0;
    for (const item of groups[0].elements) {
      if (!matchesScope(item)) continue;
      const { app, category: itemCategory } = item.dataset;
      totalInScope++;
      counts.set(itemCategory, (counts.get(itemCategory) || 0) + 1);
      if (!category.value || category.value === itemCategory) matched.add(app);
    }
    for (const { container, elements } of groups) {
      for (const element of elements) {
        const hide = !matched.has(element.dataset.app);
        if (element.hidden !== hide) element.hidden = hide;
      }
      if (reorder) {
        const order = sortBy[sort.value];
        const sorted = [...elements].sort((a, b) => order(a.dataset, b.dataset) || sortBy.name(a.dataset, b.dataset));
        container.append(...sorted);
      }
    }
    count.textContent = matched.size;
    empty.hidden = matched.size !== 0;
    listError.hidden = !(listFailed && section === 'app' && !hereList());
    if (!listError.hidden) empty.hidden = true;
    empty.textContent = favoritesOnly && !groups[0].elements.some(item => favorites.has(item.dataset.app) && (item.dataset.section || 'app') === section)
      ? empty.dataset.emptyFavorites : emptyFilters;
    title.textContent = favoritesOnly ? title.dataset.favoritesTitle : catalogTitle;
    favoritesButton.setAttribute('aria-pressed', favoritesOnly);
    favoritesButton.classList.toggle('on', favoritesOnly);
    catalogButton.setAttribute('aria-pressed', !favoritesOnly);
    catalogButton.classList.toggle('on', !favoritesOnly);
    for (const button of levelButtons) {
      const active = button.dataset.catalogLevel === level;
      button.classList.toggle('on', active);
      button.setAttribute('aria-pressed', active);
    }
    for (const button of kindButtons) {
      const active = button.dataset.catalogKind === kind;
      button.classList.toggle('on', active);
      button.setAttribute('aria-pressed', active);
    }
    for (const select of filterSelects) select.closest('label')?.classList.toggle('is-set', Boolean(select.value));
    for (const button of categoryButtons) {
      const key = button.dataset.catalogCategory;
      button.hidden = Boolean(key) && !(button.dataset.sections || '').split(' ').includes(section);
      const active = !favoritesOnly && key === category.value;
      button.classList.toggle('on', active);
      button.setAttribute('aria-pressed', active);
      button.querySelector('[data-category-count]').textContent = key ? (counts.get(key) || 0) : totalInScope;
    }
    for (const group of document.querySelectorAll('.category-group')) group.hidden = ![...group.querySelectorAll('.cat')].some(button => !button.hidden);
    loadVisibleMedia();
  }

  function setInstallOnly(active) {
    installOnly = active;
    installFilter.setAttribute('aria-pressed', String(active));
  }

  window.addEventListener('native-installable', ({detail}) => {
    installFilter.disabled = !detail.available;
    systemKey = detail.system || systemKey;
    const base = detail.available && Array.isArray(detail.base) ? new Set(detail.base) : undefined;
    const baseChanged = (base?.size ?? -1) !== (nativeBase?.size ?? -1) || (base && [...base].some(id => !nativeBase.has(id)));
    nativeBase = base;
    if (baseChanged) render();
    const next = new Set(detail.ids);
    const changed = next.size !== installable.size || [...next].some(id => !installable.has(id));
    installable = next;
    if (installOnly && changed) render();
  });
  installFilter.addEventListener('click', () => {
    setInstallOnly(!installOnly);
    render();
  });

  function switchView(showFavorites) {
    if (favoritesOnly === showFavorites) return;
    favoritesOnly = showFavorites;
    setInstallOnly(false);
    search.value = provider.value = starsMin.value = levelAi.value = program.value = languageAi.value = licenseAi.value = '';
    kind = 'all';
    category.value = favoritesOnly ? '' : initialCategory;
    level = favoritesOnly ? 'all_apps' : initialLevel;
    catalog.scrollTop = 0;
    render();
  }
  for (const tab of sectionTabs) tab.addEventListener('click', () => { if (tab.getAttribute('aria-disabled') !== 'true') { setSection(tab.dataset.sectionTab); tab.focus({preventScroll: true}); } });
  for (const tab of [...sectionTabs, ...soonTabs]) tab.addEventListener('keydown', event => moveInSections(event, tab));
  for (const button of kindButtons) button.addEventListener('click', () => { kind = button.dataset.catalogKind; render(); });
  for (const button of explainButtons) button.addEventListener('click', () => setExplain(button.dataset.explain));
  for (const button of explainButtons) button.addEventListener('keydown', event => {
    const at = explainButtons.indexOf(button);
    const next = {ArrowRight: explainButtons[(at + 1) % explainButtons.length], ArrowLeft: explainButtons[(at + explainButtons.length - 1) % explainButtons.length], Home: explainButtons[0], End: explainButtons.at(-1)}[event.key];
    if (!next) return;
    event.preventDefault();
    next.focus();
    setExplain(next.dataset.explain);
  });
  // The scripts of the App tabs set aria-pressed and `on` on every `.bar .seg > *`: an item that is off must not become a toggle.
  for (const tab of document.querySelectorAll('[data-ai-soon]')) new MutationObserver(() => { if (tab.hasAttribute('aria-pressed')) tab.removeAttribute('aria-pressed'); if (tab.classList.contains('on')) tab.classList.remove('on'); }).observe(tab, {attributes: true, attributeFilter: ['aria-pressed', 'class']});
  filterOptions();
  for (const select of [starsMin, levelAi, program, languageAi, licenseAi]) select.addEventListener('change', () => render());
  catalog.addEventListener('favorites-changed', () => render());
  favoritesButton.addEventListener('click', () => switchView(true));
  catalogButton.addEventListener('click', () => switchView(false));
  search.addEventListener('input', () => {
    clearTimeout(searchTimer);
    searchTimer = setTimeout(render, 120);
  });
  provider.addEventListener('change', () => render());
  category.addEventListener('change', () => {
    const selected = categoryButtons.find(button => button.dataset.catalogCategory === category.value);
    const group = selected?.closest('.category-group');
    if (group) group.open = true;
    render();
  });
  sort.addEventListener('change', () => render({ reorder: true }));
  catalog.addEventListener('releases-changed', () => {
    if (sort.value === 'latest') render({ reorder: true });
  });

  for (const button of levelButtons) button.addEventListener('click', () => {
    level = button.dataset.catalogLevel;
    render();
  });
  for (const button of categoryButtons) button.addEventListener('click', () => {
    if (favoritesOnly) level = initialLevel;
    favoritesOnly = false;
    category.value = button.dataset.catalogCategory;
    render();
  });
  resetFilters.addEventListener('click', () => {
    search.value = provider.value = category.value = starsMin.value = levelAi.value = program.value = languageAi.value = licenseAi.value = '';
    kind = 'all';
    sort.value = section === 'ai' ? 'stars' : 'featured';
    level = favoritesOnly ? 'all_apps' : initialLevel;
    setInstallOnly(false);
    render({ reorder: true });
  });

  const layouts = [...document.querySelectorAll('[data-layout]')];
  for (const button of layouts) button.addEventListener('click', () => {
    const tableActive = button.dataset.layout === 'table';
    grid.hidden = tableActive;
    table.hidden = !tableActive;
    for (const item of layouts) item.setAttribute('aria-pressed', item === button);
    catalog.scrollTop = 0;
    loadVisibleMedia();
  });

  render();
})();
