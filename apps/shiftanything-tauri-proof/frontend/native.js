/* Typed native operations only; all mutations require the Rust approval contract. */
(() => {
  const invoke = window.__TAURI__.core.invoke;
  const it = document.documentElement.lang === 'it';
  const status = document.querySelector('.status > span');
  window.addEventListener('error', event => {status.textContent = `Proof error: ${event.message}`;});
  // The tab labels are upper case in the text itself (the visual check reads it); the «coming soon» tags inside a tab keep their markup.
  const upper = node => { for (const child of node.childNodes) { if (child.nodeType === Node.TEXT_NODE) child.nodeValue = child.nodeValue.toUpperCase(); else upper(child); } };
  for (const node of document.querySelector('.bar .seg').children) upper(node);
  const note = it ? 'Prova di sola lettura' : 'Read-only proof';
  const catalogById = new Map();
  for (const node of document.querySelectorAll('[data-view]:not([data-view="manage"])')) {
    node.dataset.proofUnavailable = '';
    node.setAttribute('aria-disabled', 'true');
    node.title = note;
    if (node instanceof HTMLButtonElement) node.disabled = true;
  }
  document.addEventListener('click', event => {
    const link = event.target.closest('a');
    if (!link) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    const social = new Map([
      ['https://promptica.it/','website'],
      ['https://www.linkedin.com/company/promptica/','linkedin'],
      ['https://www.instagram.com/promptica_ai','instagram'],
      ['https://x.com/Pampaeyes','x'],
      ['https://discord.gg/Xrg2kksz2m','discord'],
      ['https://github.com/pampa-stack/shiftanything/releases','releases'],
    ]).get(link.href);
    const detailAction = link.closest('[data-app-content]')?.querySelector('[data-native-app], [data-catalog-link]');
    const appId = link.dataset.catalogLink || link.closest('[data-app]')?.dataset.app
      || detailAction?.dataset.nativeApp || detailAction?.dataset.catalogLink;
    const open = social && link.closest('.footer-brand, .promptica-links, .launcher-update') ? invoke('open_social_link', {link:social})
      : appId ? invoke('open_catalog_link', {appId,target:link.getAttribute('href')}) : null;
    if (open) {
      open.then(() => {
        status.textContent = it ? 'Link aperto nel browser esterno' : 'Link opened in external browser';
      }).catch(error => {status.textContent=String(error);});
    }
  }, true);
  for (const cell of document.querySelectorAll('.catalog-grid .cell')) {
    if (!cell.querySelector('.c-alt')) {
      const alternative = document.createElement('div');
      alternative.className = 'c-alt';
      cell.querySelector('.release-meta').before(alternative);
    }
  }
  const rect = element => {
    const r = element.getBoundingClientRect();
    return {x:r.x,y:r.y,width:r.width,height:r.height};
  };
  async function metrics() {
    if (!current?.isolated_profile || !document.querySelector('.body').getClientRects().length) return;
    const cards = [...document.querySelectorAll('.catalog-grid .cell:not([hidden])')];
    const report = {
      language: document.documentElement.lang,
      viewport: {x:0,y:0,width:innerWidth,height:innerHeight},
      header:rect(document.querySelector('.top')), toolbar:rect(document.querySelector('.bar')), rail:rect(document.querySelector('.rail')),
      navigation:[...document.querySelector('.bar .seg').children].filter(node => !node.hidden && !node.classList.contains('sr-only')).map(node => node.textContent.trim()),
      cards:cards.map(cell => ({id:cell.dataset.app,rect:rect(cell),preview:rect(cell.querySelector('.preview-shot')),
        logo_loaded:(cell.querySelector('.product-icon')?.naturalWidth ?? 0) > 1,
        preview_loaded:(cell.querySelector('.preview-shot img')?.naturalWidth ?? 0) > 1})),
    };
    await invoke('record_visual_metrics', {report});
  }
  let current;
  let debounce;
  function measureSoon() {
    if (!current?.isolated_profile) return;
    clearTimeout(debounce);
    debounce = setTimeout(() => metrics().catch(error => {
      actionError = String(error);
      status.textContent = actionError;
    }), 300);
  }
  document.addEventListener('load', measureSoon, true);
  document.addEventListener('scroll', measureSoon, true);
  document.addEventListener('input', measureSoon);
  document.addEventListener('change', measureSoon);
  document.addEventListener('click', measureSoon);
  if (document.fonts?.ready) document.fonts.ready.then(measureSoon);
  else measureSoon();
  let actionError = '';
  status.setAttribute('role','status');
  status.setAttribute('aria-live','polite');
  let favoritesKey;
  window.addEventListener('native-favorite-request',async event=>{
    try {
      const ids=await invoke('set_favorite',{appId:event.detail.id,favorite:event.detail.favorite});
      favoritesKey=JSON.stringify(ids);
      window.dispatchEvent(new CustomEvent('native-favorites',{detail:ids}));
    } catch(error) {actionError=String(error);status.textContent=actionError;}
  });
  window.showDownloadProgress = showDownloadProgress;
  let paintKey;
  let requesting = false;
  const confirmation = document.createElement('dialog');
  confirmation.className = 'native-confirmation';
  confirmation.setAttribute('aria-labelledby', 'native-confirmation-title');
  confirmation.innerHTML = `<form method="dialog"><h2 id="native-confirmation-title"></h2><p></p><pre class="native-license" tabindex="0" role="region" aria-label="${it?'Testo della licenza':'License text'}" hidden></pre><label class="native-first-open" hidden><input type="checkbox"> ${it?'Apri dopo l’installazione e mostra nel Dock':'Open after installation and show in the Dock'}</label><div class="native-decision"><button type="button" data-reject>${it?'Rifiuta':'Reject'}</button><button type="button" data-approve>${it?'Approva':'Approve'}</button></div></form>`;
  const firstOpen = confirmation.querySelector('.native-first-open');
  const launchCheckbox = firstOpen.querySelector('input');
  document.body.append(confirmation);
  const labels = it ? {install:'Installa',update:'Aggiorna',open:'Apri',remove:'Rimuovi',cancel:'Annulla operazione',update_all:'Aggiorna tutte'} : {install:'Install',update:'Update',open:'Open',remove:'Remove',cancel:'Cancel operation',update_all:'Update all'};
  let pendingId;
  let pendingConsent, pendingAiId;
  const sizeFormatter = new Intl.NumberFormat(document.documentElement.lang, {maximumFractionDigits: 1});
  const platformLabels = {MacOs:'macOS', Windows:'Windows', Linux:'Linux'};
  const unavailableSize = it ? 'Dimensione non disponibile' : 'Size unavailable';
  const https = url => typeof url === 'string' && url.startsWith('https://');
  // A card that came from the signed file (`remote`) never sends the main button to its `website`: only to its repository
  // or to a source inside it. Its website is a secondary link in the detail page.
  const projectGuide = entry => [entry?.review?.source, entry?.remote ? undefined : entry?.website, entry?.repo].find(https);
  function manualDownload(entry, platform) {
    const release = entry?.release?.source;
    if (https(release) && /^https:\/\/github\.com\/[^/]+\/[^/]+\/releases(?:[/?#]|$)/.test(release)) {
      return {label:it?'Rilasci GitHub':'GitHub releases', target:release};
    }
    const channel = entry?.distribution?.find(item => item.platform === platform && https(item.source));
    if (channel) return {label:it?'Fonte ufficiale':'Official source', target:channel.source};
    const target = [entry?.repo, entry?.remote ? undefined : entry?.website].find(https);
    if (!target) return {label:it?'Download non disponibile':'Download unavailable'};
    return {label:target.startsWith('https://github.com/') ? 'GitHub' : (it?'Fonte ufficiale':'Official source'), target};
  }
  const dateFormatter = new Intl.DateTimeFormat(document.documentElement.lang, {
    year:'numeric', month:'short', day:'numeric', timeZone:'UTC'
  });
  const unavailableDate = it ? 'Data non disponibile' : 'Date unavailable';
  const phases = it ? {
    downloading:'Download in corso', reconnecting:'Connessione in ripristino', verifying:'Verifica del pacchetto',
    queued:'Download in coda', waiting:'In attesa dell’installatore', installing:'Installazione in corso', removing:'Rimozione in corso', cancelling:'Annullamento in corso',
  } : {
    downloading:'Downloading', reconnecting:'Reconnecting', verifying:'Verifying package',
    queued:'Download queued', waiting:'Waiting for installer', installing:'Installing', removing:'Removing', cancelling:'Cancelling',
  };
  const versionKey = value => (value || '').replace(/^[vV](?=\d)/, '');
  const setText = (element, value) => { if (element && element.textContent !== value) element.textContent = value; };
  function releasePresentation(snapshot, appId) {
    const live = snapshot.release_assets?.[appId];
    if (!live) return;
    const documented = catalogById.get(appId)?.release;
    const documentedVersion = versionKey(documented?.version);
    const sameRelease = Boolean(documentedVersion)
      && [live.tag, live.version].some(value => versionKey(value) === documentedVersion);
    const timestamp = live.published_at === null ? null : new Date(live.published_at * 1000);
    const date = timestamp || (sameRelease && documented?.date ? new Date(documented.date + 'T00:00:00Z') : null);
    const day = date && Number.isFinite(date.getTime()) ? date.toISOString().slice(0,10) : '';
    const size = live.bytes > 0
      ? `${sizeFormatter.format(live.bytes / 1000000)} MB · ${platformLabels[snapshot.platform.os]}`
      : unavailableSize;
    return {version:live.version, day, dateLabel:day ? dateFormatter.format(date) : unavailableDate, size, sameRelease};
  }
  function documentedPackage(appId, os) {
    if (!platformLabels[os]) return;
    const entry = catalogById.get(appId);
    const platform = os.toLowerCase();
    const flatpak = entry?.distribution?.find(channel =>
      channel.platform === platform && channel.manager === 'flatpak' && channel.download_size > 0);
    if (flatpak) return {
      size:`${sizeFormatter.format(flatpak.download_size / 1000000)} MB · Linux · Flatpak`,
      source:flatpak.download_size_source || flatpak.source,
    };

    const size = entry?.release?.packages?.find(pkg => pkg.platform === platform && pkg.size_min > 0);
    if (!size) return;
    const low = sizeFormatter.format(size.size_min / 1000000);
    const high = sizeFormatter.format((size.size_max ?? size.size_min) / 1000000);
    return {size:`${low === high ? low : low + '–' + high} MB · ${platformLabels[os]}`, source:entry.release.source};
  }
  function applyDetailPackages(output, snapshot, appId, release) {
    if (!output) return;
    const currentOs = snapshot.platform?.os;
    const useDocumented = !release || release.sameRelease;
    const platforms = useDocumented ? Object.keys(platformLabels) : [currentOs];
    const releaseSource = useDocumented ? catalogById.get(appId)?.release?.source : undefined;
    const packages = platforms.flatMap(os => {
      const documented = useDocumented ? documentedPackage(appId, os) : undefined;
      if (os === currentOs && release && release.size !== unavailableSize) return [{size:release.size, source:releaseSource}];
      return documented ? [documented] : [];
    });
    const sizeMissing = missingDownloadSize(snapshot, appId);
    const key = JSON.stringify([packages, sizeMissing]);
    if (output.dataset.packageSizes === key) return;
    output.dataset.packageSizes = key;
    if (!packages.length) { setText(output, sizeMissing); return; }
    output.replaceChildren(...packages.map(pkg => {
      const row = document.createElement('div');
      if (pkg.source) {
        const source = document.createElement('a');
        source.className = 'size-source';
        source.href = pkg.source;
        source.dataset.catalogLink = appId;
        source.textContent = pkg.size;
        row.append(source);
      } else {
        row.textContent = pkg.size;
      }
      return row;
    }));
  }
  function applyReleaseDate(output, release) {
    if (!output) return;
    const previous = output.querySelector('time');
    if (!release.day) { setText(output, release.dateLabel); return; }
    if (previous?.dateTime === release.day) return;
    const time = document.createElement('time');
    time.dateTime = release.day;
    time.textContent = release.dateLabel;
    output.replaceChildren(time);
  }
  function downloadPercent(progress) {
    if (!(progress?.total > 0) || !Number.isFinite(progress.done)) return;
    return Math.max(0, Math.min(100, Math.floor(progress.done * 100 / progress.total)));
  }
  function progressLabel(progress) {
    const label = phases[progress?.phase] || '';
    const percent = downloadPercent(progress);
    return percent === undefined ? label : `${label} · ${percent}%`;
  }
  function showDownloadProgress(container, progress, appName, fallback = '') {
    const label = progressLabel(progress);
    let output = container.querySelector('.download-label');
    if (!output) {
      output = document.createElement('span');
      output.className = 'download-label';
      container.replaceChildren(output);
    }
    setText(output, label || fallback);
    let bar = container.querySelector('progress');
    const phase = progress?.phase;
    if (phase !== 'downloading' && phase !== 'reconnecting' && phase !== 'installing') {
      bar?.remove();
      return;
    }
    if (!bar) {
      bar = document.createElement('progress');
      bar.max = 100;
      container.append(bar);
    }
    bar.setAttribute('aria-label', `${phases[phase]} · ${appName}`);
    const percent = phase === 'installing' ? undefined : downloadPercent(progress);
    if (percent === undefined) bar.removeAttribute('value');
    else if (bar.position < 0 || bar.value !== percent) bar.value = percent;
  }
  const {appActivity, cardMessage} = window.shiftActivity.create({it, progressLabel});
  window.nativeAppActivity = appActivity;
  function missingDownloadSize(snapshot, appId) {
    const delivery = catalogById.get(appId)?.delivery;
    if (delivery === 'web' || delivery === 'repo') return it?'Nessun download':'No download';
    if (delivery === 'self-hosted') return it?'Dipende dalla configurazione':'Varies by setup';
    const system = platformLabels[snapshot.platform?.os];
    // An app the project does not build for this system has no size to detect here (#480): say nothing, never «unavailable · <this system>».
    // The sizes of the systems it supports are drawn from the documented packages.
    if (unsupportedHere(catalogById.get(appId), snapshot.platform?.os?.toLowerCase())) return '';
    return !system ? unavailableSize : it?`Dimensione non rilevata · ${system}`:`Size unavailable · ${system}`;
  }
  function updateCatalogReleases(snapshot) {
    let datesChanged = false;
    // The AI section (#115) has no installer and no package: its cards keep the commit date and the licence Doop drew.
    for (const node of document.querySelectorAll('.catalog-grid .cell[data-app]:not([data-section="ai"]), .catalog-row[data-app]:not([data-section="ai"])')) {
      const release = releasePresentation(snapshot, node.dataset.app);
      if (release) {
        if (node.dataset.release !== release.day) {
          node.dataset.release = release.day;
          datesChanged = true;
        }
        applyReleaseDate(node.querySelector('.release-meta > div:first-child > div:last-child'), release);
      }
      const documented = !release || release.sameRelease ? documentedPackage(node.dataset.app, snapshot.platform?.os) : undefined;
      const size = release && release.size !== unavailableSize ? release.size
        : documented?.size ?? missingDownloadSize(snapshot, node.dataset.app);
      if (size) setText(node.querySelector('.release-meta > div:last-child > div:last-child'), size);
    }
    if (datesChanged) document.querySelector('[data-catalog]').dispatchEvent(new Event('releases-changed'));
  }
  // The newest release has no package for this system, so an older one is offered (#105).
  function standInNote(snapshot, app) {
    const withoutChecksum = app?.update_without_checksum;
    if (withoutChecksum && app.installed_version !== withoutChecksum) {
      return it ? `Aggiornamento senza hash: la versione ${withoutChecksum} non pubblica un SHA-256 per questo pacchetto.`
        : `Update without a checksum: version ${withoutChecksum} does not publish a SHA-256 for this package.`;
    }
    const newer = app?.newer_without_package;
    const offered = app?.latest_version;
    if (!newer || !offered || app.installed_version === newer) return undefined;
    const system = platformLabels[snapshot.platform?.os] || (it?'questo sistema':'this system');
    return it ? `La ${newer} non ha ancora un pacchetto per ${system}: qui la più recente è la ${offered}.`
      : `${newer} has no package for ${system} yet; ${offered} is the newest here.`;
  }
  // Sentences for the codes of `install_reasons` (crates/core/src/auto_check.rs `NotOffered`) and `install_blocked`; English is the key.
  const notOfferedReasons = {
    system:['Install checks are not ready for this system yet.','I controlli di installazione non sono ancora pronti per questo sistema.'],
    unchecked:['No checked package for this system.','Nessun pacchetto controllato per questo sistema.'],
    format:['This package format is not supported yet.','Questo formato di pacchetto non è ancora supportato.'],
    installer_pkg:['It needs a system installer (.pkg), not supported yet.','Serve un installatore di sistema (.pkg), non ancora supportato.'],
    program_without_app:['The package is a bare program, not an app: not supported yet.','Il pacchetto è un programma nudo, non un’app: non ancora supportato.'],
    nested_archive:['The package is an archive inside an archive: not supported yet.','Il pacchetto è un archivio dentro un archivio: non ancora supportato.'],
    needs_rule:['It needs an install step this version does not have.','Serve un passo di installazione che questa versione non ha.'],
    layout:['The check did not record how this package starts the app.','Il controllo non ha registrato come si avvia l’app da questo pacchetto.'],
    no_identity:['The check did not record this app’s identity (macOS).','Il controllo non ha registrato l’identità dell’app (macOS).'],
    expired:['The last check is more than 30 days old.','L’ultimo controllo ha più di 30 giorni.'],
    // `install_blocked` (apps/shiftanything-tauri-proof/src/session.rs `Blocked`): what this run observed about an offered app.
    release_unreadable:['The latest release could not be read now.','Non si riesce a leggere ora l’ultima release.'],
    no_release:['The project has published no release.','Il progetto non ha pubblicato nessuna release.'],
    no_package:['This release has no package this launcher can install on this system.','Questa release non ha un pacchetto che questo launcher sa installare per questo sistema.'],
    release_not_checked:['The latest release has not been checked yet.','L’ultima release non è ancora stata controllata.'],
    checked_file_gone:['The release no longer carries the exact file the check approved.','La release non ha più il file esatto approvato dal controllo.'],
    snapd_missing:['Install snapd with your Linux distribution, then try again.','Installa snapd con il gestore della tua distribuzione Linux e riprova.'],
    snapd_unavailable:['Start the snapd service, then try again.','Avvia il servizio snapd e riprova.'],
    snap_conflicting_install:['The installed snap does not match the reviewed package.','Lo snap installato non corrisponde al pacchetto verificato.'],
    snap_host_required:['Use the native launcher on the host to manage this package.','Per gestire questo pacchetto usa il launcher nativo sul sistema host.'],
    github_limit:['GitHub’s request limit was reached: try again later, this button turns on by itself when the limit ends.','Limite di richieste di GitHub raggiunto: riprova più tardi, questo pulsante si riattiva da solo quando il limite scade.'],
    flatpak_unavailable:['Flatpak cannot install this app on this system now.','Flatpak non può installare questa app su questo sistema ora.'],
  };
  const notOfferedReason = code => notOfferedReasons[code]?.[it ? 1 : 0];
  // The project says it has nothing for this system: the button shows «Unsupported», and the filter leaves the app out.
  function unsupportedHere(entry, platform) {
    return Boolean(platform && entry?.platform_scope_complete && !entry.platform_support?.[platform]
      && !entry.release?.packages?.some(pkg => pkg.platform === platform)
      && !entry.distribution?.some(channel => channel.platform === platform));
  }
  // The code the button words as its reason line, if any (`install_reasons`, then `install_blocked`).
  const reasonCode = (snapshot, appId) => snapshot.install_reasons?.[appId] ?? snapshot.install_blocked?.[appId];
  // «Si installano qui» (#473, #477): the apps that have «Installa» here, or are already installed here («Apri»). An app whose button shows
  // a manual download, «Unsupported» or a reason is not one. Needs no release read: an app not read yet is offered, as its button is
  // «Install» or «Checking…».
  function installsHere(snapshot, appId, app, offered) {
    if (app?.installed) return true;
    return offered.has(appId) && !unsupportedHere(catalogById.get(appId), snapshot.platform?.os?.toLowerCase()) && !reasonCode(snapshot, appId);
  }
  function primaryAction(snapshot, appId, app, verified) {
    const entry = catalogById.get(appId);
    const platform = snapshot.platform?.os?.toLowerCase();
    if (app?.job) return {label:it?'In corso…':'Working…', enabled:false, busy:true};
    const standIn = standInNote(snapshot, app);
    if (app?.installed) {
      const available = app.detected && snapshot.lifecycle_enabled;
      if (app.update_available) return {label:labels.update, enabled:Boolean(available && app.compatible && app.installable), operation:'update', reason:standIn};
      return {label:labels.open, enabled:Boolean(available && app.can_open !== false), operation:'open', reason:standIn};
    }
    if (unsupportedHere(entry, platform)) {
      return {label:it?'🔒 Non supportata':'🔒 Unsupported', reason:it?'Il progetto non supporta questo sistema.':'The project does not support this system.'};
    }
    if (entry?.delivery === 'repo' && https(entry.repo)) {
      return {label:it?'Codice sorgente':'Source code', target:entry.repo};
    }
    if (verified && app?.detected && app.compatible && app.installable) return {label:labels.install, enabled:snapshot.lifecycle_enabled, operation:'install', reason:standIn};
    // An app the list offers «Install» on this system keeps the «Install» button when today's release cannot be installed (a reason, a release
    // not read or not checked yet): never a download elsewhere. The App section lists these apps (#642), so none shows «GitHub releases».
    if (verified) {
      const why = standIn || notOfferedReason(reasonCode(snapshot, appId));
      if (!why && snapshot.install_checks_pending?.includes(appId)) {
        return {label:it?'Controllo…':'Checking…', enabled:false, busy:true, reason:it?'Controllo del pacchetto…':'Checking package…'};
      }
      return {label:labels.install, enabled:false, reason:why || (it?'Il pacchetto di questa release non è pronto ora.':'The package of this release is not ready now.')};
    }
    if (entry?.delivery === 'web' && !entry.remote && https(entry.website)) {
      return {label:it?'Apri nel browser':'Open in browser', target:entry.website};
    }
    const guide = entry?.delivery === 'self-hosted' && projectGuide(entry);
    if (guide) {
      return {
        label:it?'Guida di configurazione':'Setup guide',
        reason:it?'Si configura sul proprio computer o server seguendo la guida del progetto.':'Set it up on your computer or server using the project guide.',
        target:guide,
      };
    }
    // The reason comes from the app's own list (`install_reasons`): the page only words it. No code, no reason line.
    const why = standIn || notOfferedReason(reasonCode(snapshot, appId));
    if (!why && snapshot.install_checks_pending?.includes(appId)) {
      return {label:it?'Controllo…':'Checking…', enabled:false, busy:true, reason:it?'Controllo del pacchetto…':'Checking package…'};
    }
    return {
      ...manualDownload(entry, platform),
      reason:why,
    };
  }
  function showInstallStatus(button, action, verified, platformReady, progress) {
    const surface = button.closest('.cell, .catalog-row, [data-app-content]');
    const heart = surface?.querySelector('button[data-favorite-app]');
    if (heart && platformReady && catalogById.get(button.dataset.nativeApp)?.delivery === 'desktop') {
      // One plain line where the badge used to carry a quality label: the install cycle is run by script. No label otherwise.
      const ready = verified && action.enabled === true && Boolean(action.operation);
      let badge = heart.previousElementSibling;
      if (!ready) {
        if (badge?.classList.contains('install-indicator')) badge.remove();
      } else {
        if (!badge?.classList.contains('install-indicator')) {
          badge = document.createElement('span');
          badge.className = 'install-indicator';
          heart.before(badge);
        }
        const label = it ? 'Controllata in automatico' : 'Checked automatically';
        badge.title = label;
        badge.setAttribute('role','img');
        badge.setAttribute('aria-label',label);
      }
    }
    const actions = button.parentElement;
    const appId = button.dataset.nativeApp;
    const activity = appActivity(current, appId);
    const message = cardMessage(activity, action.reason) || undefined;
    let reason = actions.querySelector('.install-reason');
    const reserveSpace = surface?.classList.contains('cell');
    if (!reason && (message || reserveSpace || progress)) {
      reason = document.createElement('span');
      reason.className = 'install-reason download-progress';
      actions.append(reason);
    }
    if (reason) {
      reason.hidden = !message && !reserveSpace && !progress;
      showDownloadProgress(reason, progress, catalogById.get(appId)?.name || appId, message);
    }
  }
  function render(snapshot, {force = false} = {}) {
    const firstPaint = !current;
    const {updated_at: _, ...inventoryState} = snapshot.inventory;
    const nextKey = JSON.stringify([snapshot.lifecycle_enabled, snapshot.platform, inventoryState, snapshot.release_assets,
      snapshot.pending, snapshot.pending_ai, snapshot.consent, snapshot.offer_open_after_install, snapshot.open_for_update, snapshot.quitting_for_update, snapshot.progress, snapshot.favorites, snapshot.verified_installs, snapshot.offered_installs, snapshot.install_checks_pending, snapshot.install_reasons, snapshot.install_blocked]);
    current = snapshot;
    if (!force && paintKey === nextKey) return;
    paintKey = nextKey;
    if (firstPaint) measureSoon();
    window.dispatchEvent(new CustomEvent('native-snapshot',{detail:snapshot}));
    updateCatalogReleases(snapshot);
    const key=JSON.stringify(snapshot.favorites);
    if (key!==favoritesKey) {
      favoritesKey=key;
      window.dispatchEvent(new CustomEvent('native-favorites',{detail:snapshot.favorites}));
    }
    const inventory = new Map(snapshot.inventory.apps.map(app => [app.id,app]));
    const verified = new Set(snapshot.verified_installs);
    const offered = new Set(snapshot.offered_installs ?? snapshot.verified_installs);
    // The filter «Si installano qui»: the apps offered «Installa» on this system (the list the status bar counts, #468) and the installed
    // ones, minus those whose button shows a reason or a manual download (#477). It does not wait for a release read (#473).
    const installableIds = [...new Set([...offered, ...snapshot.inventory.apps.filter(app => app.installed).map(app => app.id)])]
      .filter(id => installsHere(snapshot, id, inventory.get(id), offered));
    // `base`: what the App section lists (#642): the apps the list offers «Install» on this system and the installed ones. No package, no card:
    // an offered app whose state turns off «Install» for a reason that does not pass by itself (no package, the checked file gone, the release not
    // checked, no release, a source that cannot install) leaves the section on this system. It stays, with «Install» turned off and the reason,
    // only for GitHub's request limit, which turns the button on again when it ends. An installed app stays, with its state («Le mie app»).
    const baseIds = [...new Set([...offered, ...snapshot.inventory.apps.filter(app => app.installed).map(app => app.id)])]
      .filter(id => inventory.get(id)?.installed
        || (!unsupportedHere(catalogById.get(id), snapshot.platform?.os?.toLowerCase()) && [undefined, 'github_limit'].includes(reasonCode(snapshot, id))));
    window.dispatchEvent(new CustomEvent('native-installable', {detail:{available:snapshot.lifecycle_enabled, ids:installableIds, base:baseIds, system:snapshot.platform?.os?.toLowerCase()}}));
    const detail = document.querySelector('.catalog-detail:not([hidden]) [data-app-content]');
    const primary = detail?.querySelector('[data-native-app]');
    if (primary && !detail.querySelector('.native-management')) {
      const controls = document.createElement('div');
      controls.className = 'native-management';
      for (const operation of ['remove','cancel']) {
        const button = document.createElement('button');
        button.type='button'; button.className='btn'; button.dataset.nativeApp=primary.dataset.nativeApp; button.dataset.nativeOperation=operation;
        controls.append(button);
      }
      const result = document.createElement('p'); result.className='native-result'; result.setAttribute('role','status');
      controls.append(result); detail.append(controls);
    }
    if (detail) {
      const appId = primary?.dataset.nativeApp ?? detail.querySelector('[data-catalog-link]')?.dataset.catalogLink;
      const release = releasePresentation(snapshot, appId);
      if (release) {
        setText(detail.querySelector('.detail-facts > div:first-child > div:last-child'), release.version);
        applyReleaseDate(detail.querySelector('.detail-facts > div:nth-child(2) > div:last-child'), release);
      }
      applyDetailPackages(detail.querySelector('.detail-facts > div:nth-child(3) > div:last-child'), snapshot, appId, release);
      const output = detail.querySelector('.native-result');
      if (output) {
        const activity = appActivity(snapshot, appId);
        output.title = activity.detail || '';
        setText(output, activity.label || '');
        output.hidden = !activity.label;
      }
    }
    for (const button of document.querySelectorAll('[data-native-app]')) {
      const app = inventory.get(button.dataset.nativeApp);
      const operation = button.dataset.nativeOperation;
      if (!operation) {
        const proven = verified.has(button.dataset.nativeApp);
        const action = primaryAction(snapshot, button.dataset.nativeApp, app, offered.has(button.dataset.nativeApp));
        if (button.textContent !== action.label) button.textContent = action.label;
        button.disabled = !(action.enabled || action.target);
        button.title = progressLabel(snapshot.progress[app?.id]) || action.reason || action.label;
        button.classList.toggle('solid', action.operation === 'install' && action.enabled === true);
        if (action.operation) button.dataset.nativePrimaryOperation = action.operation;
        else delete button.dataset.nativePrimaryOperation;
        if (action.busy) button.setAttribute('aria-busy', 'true');
        else button.removeAttribute('aria-busy');
        if (action.target) button.dataset.externalTarget = action.target;
        else delete button.dataset.externalTarget;
        showInstallStatus(button, action, proven, Boolean(snapshot.platform), snapshot.progress[button.dataset.nativeApp]);
        continue;
      }
      button.textContent = labels[operation];
      const allowed = app?.detected && (operation === 'cancel' ? !!app.job : !app.job && ({install:!app.installed && app.compatible && app.installable,open:app.installed && app.can_open !== false,remove:app.installed && app.can_remove !== false,update:app.installed && app.compatible && app.installable && app.update_available})[operation]);
      const cancelling = operation === 'cancel' && snapshot.progress[app?.id]?.phase === 'cancelling';
      button.disabled = !snapshot.lifecycle_enabled || !allowed || cancelling;
      const visible = operation === 'open' ? app?.installed
        : operation === 'update' ? app?.installed && app.update_available && !app.job : allowed;
      button.hidden = !snapshot.lifecycle_enabled || !visible;
      button.title = progressLabel(snapshot.progress[app?.id]) || (allowed ? labels[operation] : it?'Azione non disponibile nello stato nativo corrente':'Action unavailable in the current native state');
    }
    document.documentElement.dataset.nativeStarted = '';
    const controls = detail?.querySelector('.native-management');
    if (controls) controls.hidden = [...controls.children].every(child => child.hidden);
    const license = confirmation.querySelector('.native-license');
    const consent = snapshot.pending || snapshot.pending_ai ? undefined : snapshot.consent;
    if (!consent) { pendingConsent = undefined; license.hidden = true; license.textContent = ''; }
    if (snapshot.pending) {
      pendingAiId = undefined;
      if (pendingId !== snapshot.pending.id) launchCheckbox.checked = Boolean(snapshot.offer_open_after_install);
      firstOpen.hidden = !snapshot.offer_open_after_install;
      pendingId = snapshot.pending.id;
      confirmation.querySelector('h2').textContent = labels[snapshot.pending.operation];
      const destination = snapshot.isolated_profile
        ? (it ? ' · Azione nel profilo temporaneo.' : ' · Action in the temporary profile.')
        : (it ? ' · Azione su questo computer.' : ' · Action on this computer.');
      const names = ids => ids.map(id => catalogById.get(id)?.name || id).join(', ');
      const openApps = snapshot.open_for_update ?? [];
      const closing = snapshot.quitting_for_update;
      const text = openApps.length
        ? names(openApps) + (closing
          ? (it ? ' · Chiusura in corso. Rispondi all’eventuale richiesta di salvataggio.' : ' · Closing. Respond to any save prompt.')
          : (it ? ' · Le app aperte verranno chiuse e riaperte dopo l’aggiornamento. Salva il lavoro prima di continuare.' : ' · Open apps will quit and reopen after updating. Save your work before you continue.'))
        : names(snapshot.pending.apps) + destination;
      const otherApps = snapshot.pending.apps.filter(id => !openApps.includes(id));
      const otherUpdates = openApps.length && otherApps.length
        ? (it ? ' Aggiorna anche ' : ' Also update ') + names(otherApps) + '.'
        : '';
      confirmation.querySelector('p').textContent = text + otherUpdates;
      const approveButton = confirmation.querySelector('[data-approve]');
      approveButton.textContent = openApps.length ? (it ? 'Chiudi e aggiorna' : 'Quit and update') : (it ? 'Approva' : 'Approve');
      approveButton.disabled = confirmation.querySelector('[data-reject]').disabled = Boolean(closing);
      if (!confirmation.open) confirmation.showModal();
    } else if (snapshot.pending_ai) {
      pendingId = undefined;
      pendingAiId = snapshot.pending_ai.id;
      firstOpen.hidden = true;
      const ai = snapshot.pending_ai;
      const aiLabels = it
        ? {install:'Installa voce AI', remove:'Rimuovi voce AI', cancel:'Annulla ultima scrittura AI', open:'Apri cartella registrata AI'}
        : {install:'Install AI entry', remove:'Remove AI entry', cancel:'Undo last AI write', open:'Open recorded AI folder'};
      confirmation.querySelector('h2').textContent = aiLabels[ai.operation] || labels[ai.operation];
      const parts = [ai.entry];
      if (ai.tools?.length) parts.push(ai.tools.join(', '));
      parts.push(ai.scope === 'global' ? (it ? 'globale' : 'global') : (ai.project || (it ? 'progetto' : 'project')));
      const destination = snapshot.isolated_profile
        ? (it ? ' · Azione nel profilo temporaneo.' : ' · Action in the temporary profile.')
        : (it ? ' · Azione su questo computer.' : ' · Action on this computer.');
      confirmation.querySelector('p').textContent = parts.join(' · ') + destination;
      const approveButton = confirmation.querySelector('[data-approve]');
      approveButton.textContent = it ? 'Approva' : 'Approve';
      approveButton.disabled = confirmation.querySelector('[data-reject]').disabled = false;
      if (!confirmation.open) confirmation.showModal();
    } else if (consent) {
      pendingId = undefined;
      pendingAiId = undefined;
      pendingConsent = {appId:consent.app, sha256:consent.sha256};
      firstOpen.hidden = true;
      const who = `${consent.name} ${consent.version}`;
      const source = `${consent.publisher} (github.com/${consent.repo})`;
      confirmation.querySelector('h2').textContent = consent.license
        ? (it ? `Licenza di ${consent.name}` : `${consent.name} license`)
        : (it ? `Installare ${consent.name} senza il controllo di Apple?` : `Install ${consent.name} without Apple’s check?`);
      confirmation.querySelector('p').textContent = consent.license
        ? (it
          ? `${who}, pubblicata da ${source}, chiede di accettare questa licenza prima di aprire il disco di installazione. Se rifiuti non viene installato niente.`
          : `${who}, published by ${source}, asks you to accept this license before its disk image is opened. If you refuse, nothing is installed.`)
        : (it
          ? `${who} è pubblicata da ${source}. Apple non l’ha controllata. Il file scaricato è quello pubblicato. Se accetti, Sh*ftAnything la installa e toglie il blocco di quarantena solo dalla sua cartella.`
          : `${who} is published by ${source}. Apple has not checked it. The download is the published file. If you accept, Sh*ftAnything installs it and removes the quarantine mark from its own folder only.`);
      license.hidden = !consent.license;
      if (license.textContent !== (consent.license || '')) license.textContent = consent.license || '';
      const approveButton = confirmation.querySelector('[data-approve]');
      approveButton.textContent = consent.license ? (it ? 'Accetto la licenza' : 'Accept license') : (it ? 'Accetto e installa' : 'Accept and install');
      approveButton.disabled = confirmation.querySelector('[data-reject]').disabled = false;
      if (!confirmation.open) confirmation.showModal();
    } else { pendingId=undefined; pendingAiId=undefined; if (confirmation.open) confirmation.close(); }
  }
  document.addEventListener('app-detail-open', () => { if (current) render(current, {force:true}); });
  async function decide(approve) {
    if ((!pendingId && !pendingAiId && !pendingConsent) || requesting) return;
    requesting=true;
    try {
      if (pendingConsent) {
        await invoke('decide_consent',{...pendingConsent,approve});
      } else if (pendingAiId) {
        await invoke('decide_ai_action',{requestId:pendingAiId,approve});
      } else {
        const openAfterInstall = approve && !firstOpen.hidden && launchCheckbox.checked;
        if (approve && current?.open_for_update?.length) {
          render({...current,quitting_for_update:true}, {force:true});
        }
        await invoke('decide_native_action',{requestId:pendingId,approve,openAfterInstall});
      }
      render(await invoke('native_snapshot'));
    }
    catch(error) { actionError=String(error); status.textContent=actionError; }
    finally {requesting=false;}
  }
  confirmation.querySelector('[data-approve]').addEventListener('click',()=>decide(true));
  confirmation.querySelector('[data-reject]').addEventListener('click',()=>decide(false));
  confirmation.addEventListener('cancel',event=>{event.preventDefault();decide(false);});
  document.addEventListener('click',async event=>{
    const shot=event.target.closest('[data-shot]');
    if (shot?.dataset.shotOrigin?.startsWith('media/')) shot.dataset.shot=shot.dataset.shotOrigin;
    const button=event.target.closest('[data-native-app]');
    if (!button || button.disabled || requesting) return;
    event.preventDefault(); event.stopImmediatePropagation(); requesting=true; actionError='';
    try {
      if (button.dataset.externalTarget) {
        await invoke('open_catalog_link', {appId:button.dataset.nativeApp,target:button.dataset.externalTarget});
      } else {
        const operation = button.dataset.nativeOperation || button.dataset.nativePrimaryOperation;
        if (!operation) return;
        await invoke('request_native_action',{operation,apps:[button.dataset.nativeApp]});
        render(await invoke('native_snapshot'));
      }
    } catch(error) {actionError=String(error);status.textContent=actionError;}
    finally {requesting=false;}
  },true);
  async function startLauncherUpdater() {
    const banner = document.createElement('aside');
    banner.className = 'launcher-update';
    banner.hidden = true;
    banner.setAttribute('aria-label', it ? 'Aggiornamento di Sh*ftAnything' : 'Sh*ftAnything update');
    const message = document.createElement('div');
    message.setAttribute('role', 'status');
    const title = document.createElement('strong');
    const detail = document.createElement('p');
    // «Download the new version»: shown only for a copy that cannot update itself. The address comes from the native side.
    const releases = document.createElement('a');
    releases.hidden = true;
    message.append(title, detail, releases);
    const action = document.createElement('button');
    action.type = 'button';
    banner.append(message, action);
    document.querySelector('.app > .top').after(banner);

    // The outcome of the last check, in the footer next to the verified-list line (#91): a failed check used to be hidden, so it
    // looked the same as one that found nothing. It is its own status region, and the banner above is left as it is.
    const checkInfo = document.createElement('span');
    checkInfo.dataset.updateCheck = '';
    checkInfo.setAttribute('role', 'status');
    document.querySelector('.status .footer-brand').before(checkInfo);

    let update;
    let eventCount = 0;
    let pending = '';
    let commandError = '';
    function renderUpdate() {
      if (!update) return;
      const {available, status: phase, error} = update;
      const checkLine = window.shiftFormat?.updateCheckLine(update) || {text: '', title: ''};
      // Always on the page, even when empty, like the verified-list line: a region that appears with its text already in it is not always announced.
      setText(checkInfo, checkLine.text);
      if (checkInfo.title !== checkLine.title) checkInfo.title = checkLine.title;
      const restarting = phase === 'restart_pending' || phase === 'restarting';
      const hiddenError = !commandError && ['channel_disabled', 'installation_unsupported', 'check_failed'].includes(error);
      banner.hidden = hiddenError || (!available && !['downloading', 'ready', 'error'].includes(phase) && !commandError);
      title.textContent = available
        ? (it ? `Aggiornamento Sh*ftAnything ${available.version}` : `Sh*ftAnything ${available.version} update`)
        : (it ? 'Aggiornamento di Sh*ftAnything' : 'Sh*ftAnything update');

      const failed = phase === 'error' || Boolean(commandError);
      if (phase === 'ready' && (error === 'restart_failed' || commandError)) {
        detail.textContent = it ? 'Riavvio non riuscito. Puoi riprovare.' : 'Restart failed. You can try again.';
      } else if (phase === 'restart_pending') {
        detail.textContent = it ? 'Riavvio al termine delle operazioni in corso.' : 'Restarting after current operations finish.';
      } else if (phase === 'restarting') {
        detail.textContent = it ? 'Riavvio in corso…' : 'Restarting…';
      } else if (failed) {
        const errors = {
          installation_cancelled: ['Installazione annullata.', 'Installation cancelled.'],
          installation_permissions: ['Serve il permesso per aggiornare Sh*ftAnything.', 'Permission is required to update Sh*ftAnything.'],
          installation_recovery_required: ['Impossibile sostituire il launcher. La copia precedente è stata conservata.', 'The launcher could not be replaced. The previous copy was preserved.'],
          download_or_signature_failed: ['Download interrotto o firma non valida.', 'Download interrupted or invalid signature.'],
          package_changed: ['Il pacchetto è cambiato durante la richiesta della password. Nessuna modifica fatta.', 'The package changed while the password was requested. No changes were made.'],
          manual_update_needed: ['Questa versione non si può aggiornare da sola: scarica la nuova versione.', 'This version cannot update itself: download the new version.'],
          release_invalid: ['Il pacchetto di aggiornamento non ha superato la verifica.', 'The update package failed verification.'],
        };
        const text = errors[error] || ['Aggiornamento non riuscito.', 'Update failed.'];
        detail.textContent = text[it ? 0 : 1];
      } else if (phase === 'ready') {
        detail.textContent = it ? 'Aggiornamento installato. Riavvia Sh*ftAnything per applicarlo.'
          : 'Update installed. Restart Sh*ftAnything to apply it.';
      } else if (phase === 'checking' || pending === 'launcher_update_check') {
        detail.textContent = it ? 'Ricerca aggiornamenti in corso…' : 'Checking for updates…';
      } else if (phase === 'downloading' || pending === 'launcher_update_install') {
        detail.textContent = it ? 'Download e installazione in corso…' : 'Downloading and installing…';
      } else {
        detail.textContent = it ? `Versione in uso: ${update.current}` : `Current version: ${update.current}`;
      }
      const manual = error === 'manual_update_needed' && phase === 'error' && !commandError && /^https:\/\/github\.com\/pampa-stack\/shiftanything\//.test(update.releases_url || '');
      releases.hidden = !manual;
      if (manual) {
        releases.href = update.releases_url;
        releases.textContent = it ? 'Apri la pagina delle release' : 'Open the releases page';
      }
      action.hidden = manual || (!failed && !['available', 'downloading', 'ready'].includes(phase) && !restarting);
      action.disabled = Boolean(pending) || restarting || (!failed && (phase === 'downloading' || phase === 'checking'));
      action.textContent = phase === 'ready' || restarting ? (it ? 'Riavvia' : 'Restart')
        : failed ? (it ? 'Riprova' : 'Retry') : (it ? 'Installa' : 'Install');
    }

    function acceptUpdate(next) {
      update = next;
      commandError = '';
      renderUpdate();
    }

    async function runUpdate(command) {
      if (pending) return;
      pending = command;
      commandError = '';
      renderUpdate();
      const previousEventCount = eventCount;
      try {
        const result = await invoke(command);
        if (eventCount === previousEventCount) {
          const next = result?.status ? result : await invoke('launcher_update_state');
          if (eventCount === previousEventCount) acceptUpdate(next);
        }
      } catch (error) {
        if (eventCount === previousEventCount || update.status !== 'error') {
          commandError = String(error);
        }
      } finally {
        pending = '';
        renderUpdate();
      }
    }

    action.addEventListener('click', () => {
      if (update?.status === 'ready') {
        void runUpdate('launcher_update_restart');
      } else if (commandError || update?.status === 'error') {
        void runUpdate('launcher_update_check');
      } else if (update?.status === 'available') {
        void runUpdate('launcher_update_install');
      }
    });

    const previousEventCount = eventCount;
    const listen = window.__TAURI__.event?.listen;
    if (listen) {
      try {
        await listen('shift-launcher-update', ({payload}) => {
          eventCount++;
          acceptUpdate(payload);
        });
      } catch (error) {
        console.warn('Launcher update events unavailable', error);
      }
    }
    const initial = await invoke('launcher_update_state');
    if (eventCount === previousEventCount) acceptUpdate(initial);
    if (update.status === 'idle') await runUpdate('launcher_update_check');
  }

  function startProjectStats() {
    const region = document.createElement('div');
    region.className = 'project-stats';
    region.setAttribute('role', 'group');
    region.setAttribute('aria-label', it ? 'Statistiche Sh*ftAnything su GitHub' : 'Sh*ftAnything stats on GitHub');
    // Unmodified Invertocat White PNG from https://brand.github.com/foundations/logo
    region.innerHTML = '<button class="btn project-stat" type="button" data-project-page="github"><img src="brand/github.png" alt="" width="12" height="12"><span>—</span></button>'
      + '<button class="btn project-stat" type="button" data-project-page="releases"><i class="project-download" aria-hidden="true"></i><span>—</span></button>'
      + '<span class="project-stats-note" hidden></span>';
    document.querySelector('.header-actions').prepend(region);
    const formatter = new Intl.NumberFormat(document.documentElement.lang, {useGrouping:true});
    const buttons = [...region.querySelectorAll('[data-project-page]')];
    const note = region.querySelector('.project-stats-note');
    let previous = {};
    function paint(snapshot) {
      previous = snapshot;
      const labels = it ? ['Stelle GitHub', 'Download GitHub, aggiornamenti inclusi'] : ['GitHub stars', 'GitHub downloads, including updates'];
      const counts = [snapshot.counts?.stars, snapshot.counts?.downloads];
      note.hidden = !snapshot.stale || !snapshot.counts;
      note.textContent = it ? 'Cache' : 'Cached';
      buttons.forEach((button, index) => {
        const count = counts[index] == null ? null : formatter.format(counts[index]);
        const freshness = snapshot.stale ? (it ? ' · ultimo dato salvato' : ' · last saved count') : '';
        const label = count == null ? (it ? 'dato non disponibile' : 'count unavailable') : count + freshness;
        button.querySelector('span').textContent = count ?? '—';
        button.setAttribute('aria-label', `${labels[index]} · ${label}`);
        button.title = `${labels[index]} · ${label}`;
      });
    }
    buttons.forEach(button => button.addEventListener('click', () => {
      invoke('open_social_link', {link:button.dataset.projectPage}).catch(error => {status.textContent=String(error);});
    }));
    async function refresh() {
      try { paint(await invoke('project_stats', {refresh:true})); }
      catch { paint({...previous, stale:true}); }
      setTimeout(refresh, 15 * 60 * 1000);
    }
    paint({});
    invoke('project_stats', {refresh:false}).then(paint).catch(() => {}).finally(refresh);
  }

  const catalogData = window.shiftCatalogData = invoke('catalog_snapshot');
  const aiData = window.shiftAiData = invoke('ai_snapshot').then(data => ({data}), error => ({error:String(error)}));
  // Begin local IPC now, then paint after the other deferred modules have registered their listeners.
  const listenersReady = new Promise(resolve => document.addEventListener('DOMContentLoaded', resolve, {once:true}));

  let aiNotice = '';
  async function start() {
    status.textContent = it ? 'Caricamento del catalogo…' : 'Loading catalog…';
    const startTime = performance.now();
    const [catalog, firstSnapshot, ai] = await Promise.all([catalogData, invoke('native_snapshot'), aiData, listenersReady]);
    for (const app of catalog) catalogById.set(app.id, app);
    const ids = new Set([...document.querySelectorAll('.catalog-grid [data-app]:not([data-section="ai"])')].map(node => node.dataset.app));
    // A card from the signed file that could not be drawn (cards.js) is left out of the comparison: it must not stop the installs of the others.
    const undrawn = new Set(window.__shiftCardsDrawn?.failed || []);
    const expected = catalog.filter(app => !undrawn.has(app.id));
    if (expected.length !== ids.size || expected.some(app => !ids.has(app.id))) throw Error('Native catalog differs from the local template');
    // The AI entries (#115): a broken file is said in the section, never an empty list.
    const aiIds = new Set([...document.querySelectorAll('.catalog-grid [data-section="ai"]')].map(node => node.dataset.app));
    const aiEntries = ai.data?.entries;
    // 0.23: with the AI voice «Coming soon» the section is already off with its own reason; a broken file is only said when the voice is active.
    if (document.querySelector('[data-section-tab="ai"]') && (!aiEntries || aiEntries.length !== aiIds.size || aiEntries.some(entry => !aiIds.has(entry.id)))) {
      // The reason stays in the status bar (poll() writes it on every update) and the AI item is off but still focusable, with the reason as its description.
      aiNotice = (it ? 'Sezione AI non disponibile: ' : 'AI section unavailable: ') + (ai.error || (it ? 'elenco e pagina diversi' : 'list and page differ'));
      const note = document.createElement('span');
      note.id = 'section-ai-note';
      note.className = 'sr-only';
      note.textContent = aiNotice;
      document.querySelector('.sections')?.append(note);
      for (const tab of document.querySelectorAll('[data-section-tab="ai"], [data-section-soon="ai"]')) {
        tab.setAttribute('aria-disabled', 'true');
        tab.setAttribute('aria-describedby', 'section-ai-note');
        tab.title = aiNotice;
        // A tab that is already «coming soon» keeps its own tag: the reason is the description, not a second label.
        if (!tab.querySelector('.soon-tag')) {
          const off = document.createElement('em');
          off.className = 'soon-tag';
          off.textContent = it ? 'Non disponibile' : 'Unavailable';
          tab.append(off);
        }
      }
    }

    // The verified-apps list in use: its date, count for this system and where it came from (#10).
    const catalogInfo = document.createElement('span');
    catalogInfo.dataset.catalogInfo = '';
    catalogInfo.setAttribute('role', 'status');
    status.after(catalogInfo);
    // «N apps for <system>» is the number of cards the App section shows on this system (#642), not the size of the list the catalog carries:
    // a card that leaves the section at run time (no package, no card) lowers it together with the counter at the top.
    let appCount;
    let lastSnapshot;
    window.addEventListener('native-installable', ({detail}) => {
      appCount = detail.available && Array.isArray(detail.base) ? detail.base.filter(id => ids.has(id)).length : undefined;
      if (lastSnapshot) paintCatalogInfo(lastSnapshot);
    });
    function paintCatalogInfo(snapshot) {
      lastSnapshot = snapshot;
      const info = snapshot.catalog && appCount !== undefined ? {...snapshot.catalog, platform_count: appCount} : snapshot.catalog;
      setText(catalogInfo, window.shiftFormat?.catalogLine(info, snapshot.platform?.os || '', undefined, undrawn.size) || '');
      // Narrow windows cut this line with an ellipsis (see proof.css): the whole text stays in the tooltip.
      if (catalogInfo.title !== catalogInfo.textContent) catalogInfo.title = catalogInfo.textContent;
    }

    // The status bar is the live region: a newly declined or failed operation is announced there once,
    // and stays until another job runs.
    let seenResults;
    let notice = '';
    let noticeApp;
    let noticeResult;
    function announceNotices(snapshot) {
      const results = snapshot.inventory.results;
      const before = seenResults === undefined ? results : seenResults;
      for (const [key, value] of Object.entries(results)) {
        if (!key.startsWith('app:') || before[key] === value) continue;
        const id = key.slice(4);
        const activity = appActivity({progress: {}, inventory: {results: {[key]: value}}}, id);
        if (activity.notice || activity.failed) {
          noticeApp = id;
          noticeResult = value;
          notice = `${catalogById.get(id)?.name || id} · ${activity.label}`;
        }
      }
      seenResults = {...results};
      // A running job's next result is new even when it reads the same as the last one.
      for (const id of Object.keys(snapshot.progress)) delete seenResults['app:'+id];
      // The notice stays until that app runs a job again, even while other apps are busy.
      if (noticeApp && snapshot.progress[noticeApp]) notice = '';
      // A result that is gone or replaced (Open clears it without a job) takes its notice away too.
      if (noticeApp && results['app:'+noticeApp] !== noticeResult) notice = '';
    }
    function poll(snapshot) {
      render(snapshot);
      const progress = Object.entries(snapshot.progress).map(([id, job]) =>
        `${catalogById.get(id)?.name || id} · ${progressLabel(job)}`).join(' · ');
      announceNotices(snapshot);
      if (snapshot.isolated_profile) {
        const profile = snapshot.lifecycle_enabled ? (it?'Profilo temporaneo':'Temporary profile') : note;
        setText(status, `${profile} · Rust ${catalog.length} · ${snapshot.platform.os}/${snapshot.platform.arch} · ${Object.keys(snapshot.detected).length} ${it?'stati rilevati':'detected states'}${progress ? ' · ' + progress : ''}${aiNotice ? ' · ' + aiNotice : ''}`);
      } else {
        const sectionStatus = document.querySelector('[data-creator-panel]:not([hidden]), [data-prompticraft-panel]:not([hidden])')?.dataset.status;
        setText(status, [progress, notice, aiNotice].filter(Boolean).join(' · ') || (actionError && (it?'Azione non riuscita':'Action failed')) || sectionStatus || (it?'Pronto':'Ready'));
      }
      status.title = actionError;
      paintCatalogInfo(snapshot);
      const interval = snapshot.install_checks_pending?.length && performance.now() - startTime < 2000 ? 200 : 1000;
      setTimeout(() => invoke('native_snapshot').then(poll).catch(error => {status.textContent=String(error);}), interval);
    }

    poll(firstSnapshot);
  }
  startLauncherUpdater().catch(error => console.warn('Launcher update unavailable', error));
  startProjectStats();
  start().catch(error => { status.textContent=String(error); });
})();
