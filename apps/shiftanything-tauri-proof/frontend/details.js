/* Detail templates, loaded when a detail opens (#704). The page carries only the list of ids (`data-detail-ids`) and an empty
   container (`data-detail-templates`); the 1756 `<template id="app-detail-…">` are in 16 files per language,
   `details/<language>-<lot>.js`, each calling `shiftDetails.fill(lot, {id: html})`. A script file, not `fetch`: the app's CSP
   allows `script-src 'self'` and not `connect-src` for files. A lot is loaded once; one that fails to load is tried again at the
   next click and leaves the grid, the list and every other detail as they are.
   `template(id)` gives the same `<template>` element the page used to hold (same markup, numbers localized, updates from the
   signed file applied through `onTemplate`), so what opens is what opened before. */
(() => {
  const LOTS = 16;
  const language = document.documentElement.lang === 'it' ? 'it' : 'en';
  const container = document.querySelector('[data-detail-templates]');
  let ids;
  try {
    ids = new Set(JSON.parse(document.querySelector('script[data-detail-ids]')?.textContent || '[]'));
  } catch (error) {
    console.warn('Detail ids not read, no lot will load', error);
    ids = new Set();
  }
  // Same function as `lotto` in tools/dettagli_a_parte.py.
  const lotOf = id => {
    let n = 0;
    for (let i = 0; i < id.length; i++) n = (Math.imul(n, 31) + id.charCodeAt(i)) >>> 0;
    return n % LOTS;
  };
  const loaded = new Map();   // lot → {id: html}
  const loading = new Map();  // lot → Promise
  const listeners = [];
  const waiting = new Map();  // lot → {resolve, reject}

  function fill(lot, entries) {
    loaded.set(lot, entries);
    waiting.get(lot)?.resolve();
  }

  function load(lot) {
    if (loaded.has(lot)) return Promise.resolve();
    if (loading.has(lot)) return loading.get(lot);
    const promise = new Promise((resolve, reject) => {
      const script = document.createElement('script');
      waiting.set(lot, {resolve, reject});
      script.src = `details/${language}-${lot}.js`;
      script.onload = () => (loaded.has(lot) ? resolve() : reject(new Error(`details lot ${lot} empty`)));
      script.onerror = () => reject(new Error(`details lot ${lot} not loaded`));
      document.head.append(script);
    }).finally(() => {
      loading.delete(lot);
      waiting.delete(lot);
    });
    loading.set(lot, promise);
    return promise;
  }

  function materialize(lot) {
    for (const [id, html] of Object.entries(loaded.get(lot))) {
      if (!ids.has(id) || typeof html !== 'string') continue; // a stale entry or no text is never a detail (#714)
      if (document.getElementById(`app-detail-${id}`)) continue;
      const template = document.createElement('template');
      template.id = `app-detail-${id}`;
      template.innerHTML = html;
      window.shiftFormat?.localizeCatalog?.(template.content);
      for (const listener of listeners) {
        try {
          listener(template);
        } catch (error) {
          console.warn('Detail update not applied', error);
        }
      }
      (container || document.body).append(template);
    }
  }

  window.shiftDetails = {
    fill,
    // Is there a detail for this id: written in the page's list, or drawn from the signed file.
    has: id => ids.has(id) || !!document.getElementById(`app-detail-${id}`),
    onTemplate: listener => listeners.push(listener),
    // The template, or null when there is no such detail. Rejects when its lot cannot be loaded.
    async template(id) {
      const present = document.getElementById(`app-detail-${id}`);
      if (present) return present;
      if (!ids.has(id)) return null;
      const lot = lotOf(id);
      await load(lot);
      materialize(lot);
      return document.getElementById(`app-detail-${id}`);
    },
  };
})();
