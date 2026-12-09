// One place for how the catalog writes counts (stars, Flathub installs) and one author's name.
// The catalog pages carry "★ 40.3k" and "2.9M Flathub"; Find apps and Work kits use the same function,
// and the catalog's own numbers go through it on load, so a count looks the same everywhere in the active language.
(() => {
  const oneDecimal = language => new Intl.NumberFormat(language, {minimumFractionDigits: 1, maximumFractionDigits: 1});

  // Below 1,000 the whole number; from 1,000 one decimal and "k"; from 1,000,000 one decimal and "M".
  // Whole-number arithmetic, so 999,950 becomes "1.0M" and never "1000.0k".
  function count(value, language = document.documentElement.lang) {
    if (typeof value !== 'number' || !Number.isFinite(value) || value < 0) return '';
    const whole = Math.floor(value);
    if (whole < 1000) return new Intl.NumberFormat(language).format(whole);
    const thousandsTenths = Math.round(whole / 100);
    if (thousandsTenths < 10000) return `${oneDecimal(language).format(thousandsTenths / 10)}k`;
    return `${oneDecimal(language).format(Math.round(whole / 100000) / 10)}M`;
  }

  // The data names authors in English ("OpenWhispr contributors", "Jeremy Hu and contributors"). In Italian
  // they read "Collaboratori di OpenWhispr" and "Jeremy Hu e collaboratori" (the form some entries already use).
  // Anything else, such as "HandBrake Team" or a name already in Italian, is left as it is.
  function author(name, language = document.documentElement.lang) {
    if (typeof name !== 'string' || !/^it\b/i.test(language)) return name;
    const joined = /^(.+?)\s+(?:and|&|\/)\s+contributors$/i.exec(name);
    if (joined) return `${joined[1]} e collaboratori`;
    const plain = /^(.+?)\s+contributors$/i.exec(name);
    return plain ? `Collaboratori di ${plain[1]}` : name;
  }

  // The catalog's count links are written into the page as "★ 12.3k" with the whole number in their title:
  // "12,277 · GitHub stars · 2026-11-27". Rewrite the text and the number in title and aria-label.
  function localizeCatalog(root, language = document.documentElement.lang) {
    const grouped = new Intl.NumberFormat(language);
    for (const link of root.querySelectorAll('.star-count')) {
      if (link.children.length) continue;
      const title = /^(\d{1,3}(?:,\d{3})*)( · .*)$/.exec(link.getAttribute('title') || '');
      const text = count(title && Number(title[1].replace(/,/g, '')), language);
      if (!text) continue;
      if (link.textContent.startsWith('★')) link.textContent = `★ ${text}`;
      else if (link.textContent.endsWith(' Flathub')) link.textContent = `${text} Flathub`;
      else continue;
      const whole = grouped.format(Number(title[1].replace(/,/g, '')));
      for (const attribute of ['title', 'aria-label']) {
        const current = link.getAttribute(attribute);
        if (current?.startsWith(title[1])) link.setAttribute(attribute, whole + current.slice(title[1].length));
      }
    }
  }

  // The footer line about the verified-apps list in use (#10): its date, how many apps it verifies for this
  // system, where it comes from, and (when a newer one was not used) why. The codes come from the native app.
  const catalogReasons = {
    it: {key_not_configured: 'aggiornamento online non ancora attivo', network: 'rete non raggiungibile', not_published: 'nessun elenco online ancora',
      missing_signature: 'file online senza firma', bad_signature: 'firma del file online non valida', malformed: 'file online non leggibile',
      unsupported_format: 'file online più nuovo di questa versione', older: 'il file online è più vecchio', same_sequence_different_bytes: 'il file online non coincide con quello già visto',
      count_mismatch: 'file online con conteggi sbagliati', too_large: 'file online troppo grande', invalid_date: 'file online non valido',
      too_many_entries: 'file online non valido', invalid_id: 'file online non valido', no_storage: 'cartella dati non disponibile', isolated_profile: 'profilo di prova: nessun download'},
    en: {key_not_configured: 'online updates not active yet', network: 'network unreachable', not_published: 'no online list yet',
      missing_signature: 'online file has no signature', bad_signature: 'online file signature is not valid', malformed: 'online file is not readable',
      unsupported_format: 'online file is newer than this version', older: 'the online file is older', same_sequence_different_bytes: 'the online file differs from the one already seen',
      count_mismatch: 'online file counts do not match', too_large: 'online file is too large', invalid_date: 'online file is not valid',
      too_many_entries: 'online file is not valid', invalid_id: 'online file is not valid', no_storage: 'data folder not available', isolated_profile: 'verification profile: no download'},
  };
  const catalogSources = {it: {remote: 'scaricato ora', cache: 'copia salvata', bundled: 'incorporato nell’app'}, en: {remote: 'downloaded now', cache: 'saved copy', bundled: 'built into the app'}};
  const systemNames = {MacOs: 'macOS', Linux: 'Linux', Windows: 'Windows', FreeBsd: 'FreeBSD'};
  function catalogLine(info, os, language = document.documentElement.lang, undrawn = 0) {
    const system = systemNames[os] || os;
    if (!info || typeof info.date !== 'string' || !catalogSources.en[info.source]) return '';
    const key = /^it\b/i.test(language) ? 'it' : 'en';
    const day = new Date(`${info.date}T00:00:00Z`);
    const date = Number.isNaN(day.getTime()) ? info.date
      : new Intl.DateTimeFormat(key === 'it' ? 'it-IT' : 'en-GB', {day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC'}).format(day);
    const parts = [`${key === 'it' ? 'Elenco app del' : 'App list of'} ${date}`];
    if (Number.isInteger(info.platform_count)) parts.push(key === 'it' ? `${info.platform_count} app per ${system}` : `${info.platform_count} ${info.platform_count === 1 ? 'app' : 'apps'} for ${system}`);
    if (info.needs_update > 0) parts.push(key === 'it' ? `${info.needs_update} richiedono una nuova versione` : `${info.needs_update} need a newer version`);
    const why = info.source !== 'remote' && info.reason ? catalogReasons[key][info.reason] : '';
    parts.push(catalogSources[key][info.source] + (why ? ` (${why})` : ''));
    if (info.stale && Number.isInteger(info.age_days)) parts.push(key === 'it' ? `vecchio di ${info.age_days} giorni` : `${info.age_days} days old`);
    // The cards of the file (#81): how many are new, changed, not used (the first reason on hover is in the diagnostics) or not drawn.
    const cards = info.cards || {};
    if (cards.new > 0) parts.push(key === 'it' ? `${cards.new} ${cards.new === 1 ? 'scheda nuova' : 'schede nuove'}` : `${cards.new} new ${cards.new === 1 ? 'card' : 'cards'}`);
    if (cards.changed > 0) parts.push(key === 'it' ? `${cards.changed} ${cards.changed === 1 ? 'scheda aggiornata' : 'schede aggiornate'}` : `${cards.changed} ${cards.changed === 1 ? 'card' : 'cards'} updated`);
    if (cards.discarded_total > 0) parts.push(key === 'it' ? `${cards.discarded_total} ${cards.discarded_total === 1 ? 'scheda scartata' : 'schede scartate'}` : `${cards.discarded_total} ${cards.discarded_total === 1 ? 'card' : 'cards'} not used`);
    if (undrawn > 0) parts.push(key === 'it' ? `${undrawn} non disegnate` : `${undrawn} not drawn`);
    return parts.join(' · ');
  }

  // The footer line about the launcher's own update check (#91). A failed check used to be hidden, so nobody could tell it from
  // a check that found nothing. The text carries no time, so the live region speaks again only when the result changes (the check
  // runs every hour); the time of the check is the tooltip. The codes come from the native app.
  const updateCheckTexts = {
    it: {failed: 'Controllo aggiornamenti non riuscito', worked: 'Aggiornamenti controllati · nessuna novità', when: 'Ultimo controllo',
      reasons: {network: 'rete non raggiungibile', server: 'risposta di GitHub non valida', release: 'pacchetto non valido', manual: 'questa versione non si aggiorna da sola'}},
    en: {failed: 'Update check failed', worked: 'Checked for updates · nothing new', when: 'Last check',
      reasons: {network: 'network unreachable', server: 'invalid response from GitHub', release: 'invalid package', manual: 'this version cannot update itself'}},
  };
  function updateCheckLine(update, language = document.documentElement.lang, timeZone) {
    const check = update?.last_check;
    if (!check || (check.outcome !== 'failed' && check.outcome !== 'up_to_date')) return {text: '', title: ''};
    const key = /^it\b/i.test(language) ? 'it' : 'en';
    const words = updateCheckTexts[key];
    const reason = check.outcome === 'failed' && Object.hasOwn(words.reasons, check.reason) ? words.reasons[check.reason] : '';
    const text = check.outcome === 'failed' ? words.failed + (reason ? ` · ${reason}` : '') : words.worked;
    const moment = new Date(Number(check.at) * 1000);
    const title = Number.isFinite(moment.getTime()) && check.at > 0
      ? `${words.when}: ${new Intl.DateTimeFormat(key === 'it' ? 'it-IT' : 'en-GB', {dateStyle: 'medium', timeStyle: 'short', timeZone}).format(moment)}` : '';
    return {text, title};
  }

  window.shiftFormat = {count, author, localizeCatalog, catalogLine, updateCheckLine};
  if (typeof document.querySelectorAll === 'function') {
    localizeCatalog(document);
    // App detail pages are cloned from templates when they open.
    for (const template of document.querySelectorAll('template')) localizeCatalog(template.content);
  }
})();
