// Which apps Find apps shows for what was typed. First the written questions (trova-app.json, generated from the catalog's
// `functions.find`), then, always, every catalog card found by its name and by the products it replaces (`alternatives`),
// so every app is reachable even when a question also answers. The same code runs in the page and in tools/tests/test_find_match.mjs.
(() => {
  const normalize = value => value.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase().replace(/[^a-z0-9]+/g, ' ').trim();

  // A question matches when none of its `exclude` words is typed and every word of one `match` group begins a typed word.
  function questions(phrase, intents) {
    const includes = term => (' ' + phrase).includes(' ' + term);
    return phrase ? intents.filter(intent => !intent.exclude?.some(includes) && intent.match.some(group => group.every(includes))) : [];
  }

  // Every typed word (2 letters or more) must begin a word of the app's name or of a product it replaces.
  // Closest first: the exact name, then the name, then a replaced product; then more stars, then the name.
  const MAX_BY_NAME = 40;
  function byName(phrase, apps) {
    const typed = phrase.split(' ').filter(word => word.length > 1);
    if (!typed.length) return {found: [], total: 0};
    const rows = [];
    for (const app of apps) {
      const name = normalize(app.name);
      const replaced = (app.alternatives || []).map(normalize);
      const begins = text => typed.every(word => text.split(' ').some(part => part.startsWith(word)));
      const rank = name === phrase ? 0 : name.startsWith(phrase) ? 1 : begins(name) ? 2 : replaced.some(begins) ? 3 : -1;
      if (rank < 0) continue;
      const product = rank === 3 ? app.alternatives[replaced.findIndex(begins)] : '';
      const reason = product ? {it: `Nel catalogo come alternativa a ${product}`, en: `Listed in the catalog as an alternative to ${product}`} : {it: 'Corrisponde al nome', en: 'Matches the name'};
      rows.push({app, rank, name, reason});
    }
    rows.sort((a, b) => a.rank - b.rank || (b.app.stars?.count ?? 0) - (a.app.stars?.count ?? 0) || (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
    return {
      total: rows.length,
      found: rows.slice(0, MAX_BY_NAME).map(({app, reason}) => ({id: app.id, reason, source: app.website || app.repo})),
    };
  }

  // What the page shows: the questions' apps in their order, then the name matches that no question already gave.
  function search(phrase, intents, apps) {
    const matched = questions(phrase, intents);
    const named = phrase ? byName(phrase, apps) : {found: [], total: 0};
    const seen = new Set();
    const results = [...matched.flatMap(intent => intent.apps), ...named.found].filter(result => !seen.has(result.id) && seen.add(result.id));
    return {results, matched: matched.length, named: named.found.length, total: named.total};
  }

  window.shiftFind = {normalize, questions, byName, search, MAX_BY_NAME};
})();
