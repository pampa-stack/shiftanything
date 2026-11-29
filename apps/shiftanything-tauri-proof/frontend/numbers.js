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

  window.shiftFormat = {count, author, localizeCatalog};
  if (typeof document.querySelectorAll === 'function') {
    localizeCatalog(document);
    // App detail pages are cloned from templates when they open.
    for (const template of document.querySelectorAll('template')) localizeCatalog(template.content);
  }
})();
