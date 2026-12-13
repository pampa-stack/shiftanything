// Run: CHROME_BIN=<chromium> REQUIRE_CHROME=1 node --test tools/tests/test_sezioni_explain.mjs
// The Explain section (#213, #271, DESIGN 07) in a real browser: shared chrome/rail/filters/cards/detail
// design system with App and AI, catalog from ee/spiegazioni, search, category & FAQ filters, the two real
// levels (live card summary + detail switch), FAQ only at base level, side-by-side Code & Design system,
// back/Escape focus return, 3:1 control borders, ExplainCraft navigation, and 1440/900 layouts in IT & EN.
import {readFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {spawn, spawnSync} from 'node:child_process';
import {join, extname} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import {closeChromeProfile} from './chrome_profile.mjs';
import {frontendInArrivo} from './aiuti/frontend_in_arrivo.mjs';

const root = new URL('../../', import.meta.url).pathname;
// Usa le pagine con i prodotti «In arrivo» accesi: nelle pagine vere sono spenti (13 dic 2026), il codice resta provato.
const front = frontendInArrivo(root);
const read = path => JSON.parse(readFileSync(join(root, path), 'utf8'));
const curatedCount = read('crates/core/curated.json').length;
const chrome = [process.env.CHROME_BIN, 'google-chrome', 'chromium', 'chromium-browser'].filter(Boolean)
  .find(name => spawnSync(name, ['--version'], {stdio: 'ignore'}).status === 0);
if (process.env.REQUIRE_CHROME === '1' && !chrome) {
  throw new Error('REQUIRE_CHROME=1 ma Chromium non trovato (imposta CHROME_BIN)');
}
const types = {
  '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css',
  '.png': 'image/png', '.svg': 'image/svg+xml', '.jpg': 'image/jpeg',
  '.webp': 'image/webp', '.ttf': 'font/ttf',
};
const server = createServer((request, response) => {
  const [rawPath, query = ''] = request.url.split('?');
  const path = rawPath.replace(/^\/+/, '') || 'index.html';
  try {
    let data = readFileSync(join(front, path));
    if (query === 'missing-meta' && (path === 'it.html' || path === 'en.html')) {
      const html = data.toString('utf8').replace(
        /(<script type="application\/json" data-explain-data>)(.*?)(<\/script>)/s,
        (_, open, jsonText, close) => {
          const parsed = JSON.parse(jsonText);
          const handy = parsed.explained.find(e => e.id === 'handy');
          if (handy) { handy.release = ''; handy.generated_at = ''; handy.license = ''; }
          return open + JSON.stringify(parsed).replace(/<\//g, '<\\/') + close;
        },
      );
      data = Buffer.from(html, 'utf8');
    }
    response.setHeader('Content-Type', types[extname(path)] || 'application/octet-stream');
    response.end(data);
  } catch { response.statusCode = 404; response.end(); }
});
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

const borderContrastExpr = `(() => {
  const parse = value => { const m = String(value).match(/rgba?\\(([^)]+)\\)/); if (!m) return null; const [r, g, b, a = 1] = m[1].split(/[ ,\\/]+/).filter(Boolean).map(Number); return {r, g, b, a}; };
  const light = ({r, g, b}) => { const f = v => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }; return 0.2126 * f(r) + 0.7152 * f(g) + 0.722 * 0 + 0.0722 * f(b); };
  const ratio = (a, b) => { const [x, y] = [light(a), light(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
  const background = element => { for (let node = element; node; node = node.parentElement) { const c = parse(getComputedStyle(node).backgroundColor); if (c && c.a > 0.99) return c; } return {r: 8, g: 9, b: 10, a: 1}; };
  const p = document.querySelector('[data-explain-panel]');
  const fields = [...p.querySelectorAll('.explain-bar input, .explain-filters select')].filter(el => el.getClientRects().length > 0);
  return fields.map(el => ({
    name: el.dataset.explainFilter || 'search',
    ratio: ratio(parse(getComputedStyle(el).borderTopColor), background(el.parentElement)),
  }));
})()`;

test.before(async () => {
  if (!chrome) return;
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const profile = join('/tmp', `explain-test-${process.pid}`);
  test.profile = profile;
  const browser = spawn(
    chrome,
    ['--headless=new', '--disable-gpu', '--no-sandbox', `--user-data-dir=${profile}`, '--remote-debugging-port=0', 'about:blank'],
    {detached: true, stdio: ['ignore', 'ignore', 'pipe']},
  );
  test.browser = browser;
  try {
    await new Promise((resolve, reject) => {
      browser.stderr.on('data', chunk => {
        const m = String(chunk).match(/DevTools listening on ws:\/\/127\.0\.0\.1:(\d+)/);
        if (m) { test.debugPort = m[1]; clearTimeout(limite); resolve(); }
      });
      const limite = setTimeout(() => reject(new Error('DevTools non parte')), 15000);
    });
  } catch (error) {
    await closeChromeProfile(browser, profile).catch(() => {});  // Chrome che non parte non deve restare vivo (#350); non copre l'errore originale
    throw error;
  }
});

test.after(async () => {
  server.close();
  await closeChromeProfile(test.browser, test.profile);
});

async function openPage(language, width = 1440, height = 900, suffix = '') {
  const target = await (await fetch(`http://127.0.0.1:${test.debugPort}/json/new?about:blank`, {method: 'PUT'})).json();
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise(resolve => ws.addEventListener('open', resolve));
  let id = 0;
  const waiting = new Map();
  ws.addEventListener('message', event => {
    const m = JSON.parse(event.data);
    if (m.id && waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); }
  });
  const send = (method, params = {}) => new Promise(resolve => {
    const n = ++id;
    waiting.set(n, resolve);
    ws.send(JSON.stringify({id: n, method, params}));
  });
  const run = async expression => {
    const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
    if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
    return result.result?.result?.value;
  };
  await send('Page.enable');
  await send('Emulation.setDeviceMetricsOverride', {width, height, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url: `http://127.0.0.1:${server.address().port}/${language}.html${suffix}`});
  for (let i = 0; i < 120 && !(await run("document.querySelectorAll('[data-explain-app]').length > 0 && document.querySelector('.app')?.dataset.section === 'app'")); i++) {
    await sleep(200);
  }
  await sleep(300);
  return {run, send, close: async () => { await fetch(`http://127.0.0.1:${test.debugPort}/json/close/${target.id}`); ws.close(); }};
}

for (const language of ['it', 'en']) {
  test(`${language}: explain design system, catalogo, filtri, livelli, dettaglio e layout 1440/900`, {skip: !chrome && 'no Chromium', timeout: 300000}, async () => {
    const page = await openPage(language, 1440, 900);
    try {
      await page.run(`document.querySelector('[data-section-tab="explain"]').click()`);
      await sleep(400);

      const shown = await page.run(`(() => {
        const p = document.querySelector('[data-explain-panel]');
        const current = [...document.querySelectorAll('.sections .section-tab')].filter(tab => tab.hasAttribute('aria-current'));
        const rail = p.querySelector('.explain-body > .rail');
        const gridStyle = getComputedStyle(p.querySelector('.explain-grid'));
        const soonTabs = [...p.querySelectorAll('[data-explain-soon]')];
        return {
          cards: p.querySelectorAll('[data-explain-app]').length,
          pending: p.querySelectorAll('[data-explain-pending] li').length,
          panelHidden: p.hidden,
          bodyHidden: document.querySelector('.body').hidden,
          barHidden: document.querySelector('.app > .bar').hidden,
          levels: [...p.querySelectorAll('[data-explain-level]')].map(b => b.dataset.explainLevel),
          tab: document.querySelector('[data-section-tab="explain"]')?.firstChild.textContent,
          tabSoon: !!document.querySelector('[data-section-tab="explain"] .soon-tag'),
          current: current.map(tab => tab.firstChild.textContent),
          railWidth: Math.round(rail.getBoundingClientRect().width),
          gridCols: gridStyle.gridTemplateColumns.split(' ').length,
          barHeight: Math.round(p.querySelector('.explain-bar').getBoundingClientRect().height),
          soonOk: soonTabs.length === 2 && soonTabs.every(b => b.getAttribute('aria-disabled') === 'true' && !b.disabled && !!document.getElementById(b.getAttribute('aria-describedby'))?.textContent),
          firstSummaryBase: p.querySelector('.explain-summary p')?.textContent || '',
          noScroll: document.documentElement.scrollWidth <= innerWidth && p.scrollWidth <= p.clientWidth,
        };
      })()`);
      assert.ok(shown.cards > 200, `schede spiegate: ${shown.cards}`);
      assert.equal(shown.cards + shown.pending, curatedCount);
      assert.deepEqual(shown.levels, ['base', 'advanced']);
      assert.equal(shown.panelHidden, false, 'il clic apre il pannello comune');
      assert.deepEqual([shown.bodyHidden, shown.barHidden], [true, true], 'il catalogo si nasconde');
      assert.equal(shown.tab, 'Explain', 'la voce Explain è nella barra comune');
      assert.equal(shown.tabSoon, false, 'la voce Explain non dice «In arrivo»');
      assert.deepEqual(shown.current, ['Explain'], 'il clic accende solo Explain con aria-current="page"');
      assert.equal(shown.railWidth, 214, 'colonna sinistra da 214 px come App e AI');
      assert.equal(shown.gridCols, 3, 'griglia a 3 colonne a 1440 px come App e AI');
      assert.ok(shown.barHeight >= 46, `barra strumenti almeno 46 px: ${shown.barHeight}`);
      assert.equal(shown.soonOk, true, 'Preferiti e Cronologia in arrivo con aria-disabled e motivo');
      assert.equal(shown.noScroll, true, 'nessuno scorrimento laterale a 1440 px');

      // Contrasto >= 3:1 sui bordi di ricerca e menu filtro
      const borders = await page.run(borderContrastExpr);
      assert.ok(borders.length >= 3, `campi visibili in Explain: ${JSON.stringify(borders)}`);
      for (const field of borders) {
        assert.ok(field.ratio >= 3, `bordo di ${field.name} sotto 3:1: ${field.ratio}`);
      }

      // Cambio livello dalla griglia aggiorna i riassunti delle schede; tastiera frecce funziona
      const switchedList = await page.run(`(() => {
        const b = document.querySelector('[data-explain-level="base"]');
        b.focus();
        b.dispatchEvent(new KeyboardEvent('keydown', {key: 'ArrowRight', bubbles: true}));
        const advText = document.querySelector('.explain-summary p')?.textContent || '';
        const active = document.activeElement?.dataset?.explainLevel;
        document.querySelector('[data-explain-level="base"]').click();
        return {active, advText};
      })()`);
      assert.equal(switchedList.active, 'advanced');
      assert.notEqual(switchedList.advText, shown.firstSummaryBase, 'il riassunto sulla scheda cambia fra Base e Avanzato');

      // Filtri: categoria (rail <-> select con .is-set), ambito FAQ e Azzera filtri
      const filtered = await page.run(`(() => {
        const sel = document.querySelector('[data-explain-filter="category"]');
        sel.value = 'voce';
        sel.dispatchEvent(new Event('change', {bubbles: true}));
        const afterCat = {
          cards: document.querySelectorAll('[data-explain-app]').length,
          isSet: sel.closest('label').classList.contains('is-set'),
          railOn: document.querySelector('[data-explain-category="voce"]').classList.contains('on'),
        };
        document.querySelector('[data-explain-reset]').click();
        const afterReset = {
          cards: document.querySelectorAll('[data-explain-app]').length,
          isSet: sel.closest('label').classList.contains('is-set'),
        };
        document.querySelector('[data-explain-scope="faq"]').click();
        const faqCards = document.querySelectorAll('[data-explain-app]').length;
        const faqPending = document.querySelectorAll('[data-explain-pending] li').length;
        const faqPendingBadge = document.querySelector('[data-explain-pending-badge]').textContent;
        const faqPendingEmpty = !document.querySelector('[data-explain-pending-empty]').hidden;
        const faqCount = document.querySelector('[data-explain-count]').textContent;
        document.querySelector('[data-explain-reset]').click();
        return {afterCat, afterReset, faqCards, faqPending, faqPendingBadge, faqPendingEmpty, faqCount};
      })()`);
      assert.ok(filtered.afterCat.cards > 0 && filtered.afterCat.cards < shown.cards, 'filtro categoria riduce le schede');
      assert.equal(filtered.afterCat.isSet, true, 'filtro impostato ha .is-set');
      assert.equal(filtered.afterCat.railOn, true, 'la categoria nella colonna sinistra segue il filtro');
      assert.equal(filtered.afterReset.cards, shown.cards);
      assert.equal(filtered.afterReset.isSet, false);
      assert.ok(filtered.faqCards > 0 && filtered.faqCards < shown.cards, 'filtro Con FAQ attivo');
      assert.equal(filtered.faqPending, 0, 'Con FAQ: le non ancora spiegate (senza FAQ) non restano nell\'elenco');
      assert.equal(filtered.faqPendingBadge, '0', 'Con FAQ: il contatore delle non spiegate dice 0');
      assert.equal(filtered.faqPendingEmpty, true, 'Con FAQ: compare il messaggio di elenco vuoto');
      assert.ok(filtered.faqCount.includes(`${filtered.faqCards}`) && / 0 /.test(filtered.faqCount.replace(/\D+/g, ' ') + ' '), 'il contatore in alto è coerente con l\'elenco');

      // Dettaglio Handy: Logica, Codice, Design system affiancati sotto Logica, FAQ al livello base, livello avanzato, ritorno fuoco
      const expectedBlocks = language === 'it'
        ? ['Logica', 'Codice', 'Design system']
        : ['Logic', 'Code', 'Design system'];
      const detail = await page.run(`(() => {
        document.querySelector('[data-explain-app="handy"]').click();
        const d = document.querySelector('[data-explain-detail]');
        const blocks = [...d.querySelectorAll('.explain-block')];
        const [logicR, codeR, designR] = blocks.slice(0, 3).map(b => b.getBoundingClientRect());
        return {
          blocks: blocks.map(b => b.querySelector('h3').textContent),
          focus: document.activeElement?.textContent,
          pairSideBySide: codeR.right <= designR.left + 1 && Math.abs(codeR.top - designR.top) < 4,
          pairBelowLogic: codeR.top >= logicR.bottom - 1,
          sourceHasLink: !!d.querySelector('.explain-source a[href^="https://"]'),
        };
      })()`);
      assert.deepEqual(detail.blocks.slice(0, 3), expectedBlocks);
      assert.equal(detail.focus, 'Handy');
      assert.equal(detail.pairSideBySide, true, 'Codice e Design system affiancati a 1440 px');
      assert.equal(detail.pairBelowLogic, true, 'Codice e Design system sotto Logica');
      assert.equal(detail.sourceHasLink, true, 'link fonte presente nel dettaglio');

      const advanced = await page.run(`(() => {
        const b = document.querySelector('[data-explain-level="advanced"]');
        b.focus();
        b.click();
        const d = document.querySelector('[data-explain-detail]');
        return {
          focusOnLevel: document.activeElement?.dataset?.explainLevel,
          blocks: [...d.querySelectorAll('.explain-block h3')].map(h => h.textContent),
          first: d.querySelector('.explain-block li p').textContent,
        };
      })()`);
      assert.equal(advanced.focusOnLevel, 'advanced');
      assert.deepEqual(advanced.blocks, expectedBlocks);
      assert.ok(advanced.first.length > 10);

      // Versione stretta 900 px sul dettaglio: Codice e Design system ancora affiancati sotto Logica, niente scorrimento
      await page.send('Emulation.setDeviceMetricsOverride', {width: 900, height: 900, deviceScaleFactor: 1, mobile: false});
      await sleep(250);
      const detail900 = await page.run(`(() => {
        const p = document.querySelector('[data-explain-panel]');
        const d = document.querySelector('[data-explain-detail]');
        const [logicR, codeR, designR] = [...d.querySelectorAll('.explain-block')].slice(0, 3).map(b => b.getBoundingClientRect());
        return {
          railHidden: getComputedStyle(p.querySelector('.explain-body > .rail')).display === 'none',
          pairSideBySide: codeR.right <= designR.left + 1 && Math.abs(codeR.top - designR.top) < 4,
          pairBelowLogic: codeR.top >= logicR.bottom - 1,
          noScroll: document.documentElement.scrollWidth <= innerWidth && p.scrollWidth <= p.clientWidth,
        };
      })()`);
      assert.equal(detail900.railHidden, true, 'a 900 px la colonna sinistra si nasconde come nella sezione AI');
      assert.equal(detail900.pairSideBySide, true, 'a 900 px Codice e Design system restano affiancati');
      assert.equal(detail900.pairBelowLogic, true, 'a 900 px Codice e Design system sotto Logica');
      assert.equal(detail900.noScroll, true, 'nessuno scorrimento orizzontale a 900 px nel dettaglio');

      // Chiusura dettaglio con tasto Indietro -> ritorno fuoco su handy + griglia 2 colonne a 900 px
      const back = await page.run(`(() => {
        document.querySelector('[data-explain-detail] .btn').click();
        const p = document.querySelector('[data-explain-panel]');
        return {
          detailHidden: document.querySelector('[data-explain-detail]').hidden,
          focus: document.activeElement?.dataset?.explainApp,
          gridCols900: getComputedStyle(p.querySelector('.explain-grid')).gridTemplateColumns.split(' ').length,
          noScroll900: document.documentElement.scrollWidth <= innerWidth && p.scrollWidth <= p.clientWidth,
        };
      })()`);
      assert.equal(back.detailHidden, true);
      assert.equal(back.focus, 'handy');
      assert.equal(back.gridCols900, 2, 'griglia a 2 colonne a 900 px come App e AI');
      assert.equal(back.noScroll900, true, 'nessuno scorrimento orizzontale a 900 px nella griglia');

      // FAQ: visibili solo al livello base (Ackee ha 3 FAQ), nascoste al livello avanzato; Esc chiude il dettaglio
      const faqCheck = await page.run(`(() => {
        document.querySelector('[data-explain-level="base"]').click();
        document.querySelector('[data-explain-app="ackee"]').click();
        const d = document.querySelector('[data-explain-detail]');
        const baseBlocks = [...d.querySelectorAll('.explain-block h3')].map(h => h.textContent);
        const faqItems = d.querySelectorAll('.explain-faq-item').length;
        document.querySelector('[data-explain-level="advanced"]').click();
        const advBlocks = [...d.querySelectorAll('.explain-block h3')].map(h => h.textContent);
        document.dispatchEvent(new KeyboardEvent('keydown', {key: 'Escape', bubbles: true}));
        return {baseBlocks, faqItems, advBlocks, closed: d.hidden, focus: document.activeElement?.dataset?.explainApp};
      })()`);
      assert.equal(faqCheck.baseBlocks.length, 4, 'Ackee al livello base mostra anche le FAQ');
      assert.ok(faqCheck.faqItems >= 1, 'voci FAQ renderizzate');
      assert.deepEqual(faqCheck.advBlocks, expectedBlocks, 'al livello avanzato le FAQ non compaiono');
      assert.equal(faqCheck.closed, true, 'Esc chiude il dettaglio');
      assert.equal(faqCheck.focus, 'ackee', 'Esc riporta il fuoco su ackee');

      // Ricerca di handy -> 1 scheda pronta, 0 non spiegate
      const search = await page.run(`(() => {
        const s = document.querySelector('[data-explain-search]');
        s.value = 'handy';
        s.dispatchEvent(new Event('input', {bubbles: true}));
        return {
          cards: document.querySelectorAll('[data-explain-app]').length,
          pendingEmpty: !document.querySelector('[data-explain-pending-empty]').hidden,
        };
      })()`);
      assert.equal(search.cards, 1);
      assert.equal(search.pendingEmpty, true);

      // Rimando «Vai a ExplainCraft» apre la sezione Prompticraft
      const craftNav = await page.run(`(() => {
        document.querySelector('[data-explain-go-prompticraft]').click();
        return {
          section: document.querySelector('.app').dataset.section,
          pcVisible: !document.querySelector('[data-prompticraft-panel]').hidden,
        };
      })()`);
      assert.deepEqual(craftNav, {section: 'prompticraft', pcVisible: true});
    } finally {
      await page.close();
    }

    // Metadati mancanti (release / generated_at / license) nel footer di dettaglio: fallback «Non indicata» / «Not stated»
    const missingPage = await openPage(language, 1440, 900, '?missing-meta');
    try {
      await missingPage.run(`document.querySelector('[data-section-tab="explain"]').click()`);
      await sleep(300);
      const footerText = await missingPage.run(`(() => {
        document.querySelector('[data-explain-app="handy"]').click();
        return document.querySelector('[data-explain-detail] .explain-source')?.textContent || '';
      })()`);
      const fallback = language === 'it' ? 'Non indicata' : 'Not stated';
      const relLabel = language === 'it' ? 'Release: Non indicata' : 'Release: Not stated';
      assert.ok(footerText.includes(relLabel), `release mancante deve mostrare fallback: ${footerText}`);
      assert.ok(footerText.includes(`${relLabel} · ${fallback}`), `generated_at mancante deve mostrare fallback: ${footerText}`);
      assert.ok(!footerText.includes('undefined') && !footerText.includes('null'), `nessun undefined/null nel footer: ${footerText}`);
    } finally {
      await missingPage.close();
    }
  });
}
