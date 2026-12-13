// Run: CHROME_BIN=<chromium> REQUIRE_CHROME=1 node --test tools/tests/test_sezioni_prompticraft.mjs
// The Prompticraft section (#214, board 08) in a real browser: opens from the bar (keeping «In arrivo»),
// shows ExplainCraft card with Tasto E icon, attribution/license links, disabled one-click install and
// disabled Discord with no URL, working tabs + keyboard navigation, Info dialog + focus return,
// desktop 1440 and narrow 900 layouts without horizontal scroll, and resilience with the update banner.
import {readFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {spawn, spawnSync} from 'node:child_process';
import {extname, join} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import {closeChromeProfile} from './chrome_profile.mjs';
import {waitFor} from './wait_for.mjs';
import {frontendInArrivo} from './aiuti/frontend_in_arrivo.mjs';

const root = new URL('../../', import.meta.url).pathname;
// Usa le pagine con i prodotti «In arrivo» accesi: nelle pagine vere sono spenti (13 dic 2026), il codice resta provato.
const front = frontendInArrivo(root);
const chrome = [process.env.CHROME_BIN, 'google-chrome', 'chromium', 'chromium-browser'].filter(Boolean)
  .find(name => spawnSync(name, ['--version'], {stdio: 'ignore'}).status === 0);
const requireChrome = process.env.REQUIRE_CHROME === '1';
if (requireChrome && !chrome) throw new Error('REQUIRE_CHROME=1 ma Chromium non trovato (imposta CHROME_BIN)');

const types = {
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.jpg': 'image/jpeg',
  '.ttf': 'font/ttf',
};
const server = createServer((request, response) => {
  const path = request.url.split('?')[0].replace(/^\/+/, '') || 'index.html';
  try {
    const data = readFileSync(join(front, path));
    response.setHeader('Content-Type', types[extname(path)] || 'application/octet-stream');
    response.end(data);
  } catch {
    response.statusCode = 404;
    response.end();
  }
});
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

async function withPage(language, width, height, fn) {
  await new Promise(resolve => server.listen(0, resolve));
  const profile = join('/tmp', `prompticraft-test-${language}-${process.pid}-${Date.now()}`);
  const browser = spawn(
    chrome,
    ['--headless', '--disable-gpu', '--no-sandbox', `--user-data-dir=${profile}`, '--remote-debugging-port=0', 'about:blank'],
    {stdio: ['ignore', 'ignore', 'pipe'], detached: true},
  );
  let debugPort;
  try {
    await new Promise((resolve, reject) => {
      browser.stderr.on('data', chunk => {
        const m = String(chunk).match(/DevTools listening on ws:\/\/127\.0\.0\.1:(\d+)/);
        if (m) {
          debugPort = m[1];
          clearTimeout(limite); resolve();
        }
      });
      const limite = setTimeout(() => reject(new Error('DevTools non parte')), 15000);
    });
  } catch (error) {
    await closeChromeProfile(browser, profile).catch(() => {});  // Chrome che non parte non deve restare vivo (#350); non copre l'errore originale
    await new Promise(resolve => server.close(resolve));
    throw error;
  }
  let ws;
  try {
    const target = await (await fetch(`http://127.0.0.1:${debugPort}/json/new?about:blank`, {method: 'PUT'})).json();
    ws = new WebSocket(target.webSocketDebuggerUrl);
    await new Promise(resolve => ws.addEventListener('open', resolve));
    let id = 0;
    const waiting = new Map();
    ws.addEventListener('message', event => {
      const m = JSON.parse(event.data);
      if (m.id && waiting.has(m.id)) {
        waiting.get(m.id)(m);
        waiting.delete(m.id);
      }
    });
    const send = (method, params = {}) => new Promise(resolve => {
      const n = ++id;
      waiting.set(n, resolve);
      ws.send(JSON.stringify({id: n, method, params}));
    });
    const run = async expression => {
      const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
      if (result.result?.exceptionDetails) {
        throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
      }
      return result.result?.result?.value;
    };
    await send('Page.enable');
    await send('Emulation.setDeviceMetricsOverride', {width, height, deviceScaleFactor: 1, mobile: false});
    await send('Page.navigate', {url: `http://127.0.0.1:${server.address().port}/${language}.html`});
    for (let i = 0; i < 120 && !(await run("document.querySelector('.app')?.dataset.section === 'app'")); i++) await sleep(200);
    await sleep(300);
    await fn({run, send});
  } finally {
    ws?.close();
    await closeChromeProfile(browser, profile);
    await new Promise(resolve => server.close(resolve));
  }
}

for (const language of ['it', 'en']) {
  test(`${language}: Prompticraft si apre, scheda tavola 08, schede, dialogo e layout 1440/900`, {skip: !chrome && 'no Chromium'}, async () => {
    await withPage(language, 1440, 800, async ({run, send}) => {
      const initialStatus = await run("document.querySelector('footer.status > span:not([class])').textContent");
      await run("document.querySelector('[data-section-tab=\"prompticraft\"]').click()");
      await sleep(300);

      const opened = await run(`(() => {
        const panel = document.querySelector('[data-prompticraft-panel]');
        const tab = document.querySelector('[data-section-tab="prompticraft"]');
        const img = panel.querySelector('.pc-card-head img');
        const installBtn = panel.querySelector('.pc-actions .btn.solid');
        const updatesBtn = panel.querySelector('.pc-tools > .btn');
        const offBtns = [...panel.querySelectorAll('.pc-side .pc-off')];
        const links = [...panel.querySelectorAll('.pc-card a, .pc-side a')].map(a => a.href);
        const card = panel.querySelector('.pc-card').getBoundingClientRect();
        const next = panel.querySelector('.pc-next').getBoundingClientRect();
        const side = panel.querySelector('.pc-side').getBoundingClientRect();
        const topBar = document.querySelector('.top').getBoundingClientRect();
        const navItems = [...document.querySelectorAll('.sections .section-tab')].map(el => el.getBoundingClientRect());
        return {
          section: document.querySelector('.app').dataset.section,
          panelHidden: panel.hidden,
          bodyHidden: document.querySelector('.body').hidden,
          barHidden: document.querySelector('.app > .bar').hidden,
          ariaCurrent: tab.getAttribute('aria-current'),
          hasSoonTag: !!tab.querySelector('.soon-tag'),
          statusText: document.querySelector('footer.status > span:not([class])').textContent,
          iconOk: !!img && img.complete && img.naturalWidth > 0 && img.getAttribute('src') === 'brand/explain-e.svg',
          prompticaLogos: panel.querySelectorAll('img[src*="promptica"]').length,
          installAriaDisabled: installBtn.getAttribute('aria-disabled') === 'true' && !installBtn.disabled,
          installDescribedBy: installBtn.getAttribute('aria-describedby'),
          installReason: document.getElementById(installBtn.getAttribute('aria-describedby'))?.textContent || '',
          updatesAriaDisabled: updatesBtn.getAttribute('aria-disabled') === 'true' && !updatesBtn.disabled,
          updatesReason: document.getElementById(updatesBtn.getAttribute('aria-describedby'))?.textContent || '',
          offCount: offBtns.length,
          redditInPanel: /reddit/i.test(panel.textContent),
          offAllAriaDisabled: offBtns.every(b => !b.disabled && b.getAttribute('aria-disabled') === 'true' && !b.hasAttribute('href') && !!document.getElementById(b.getAttribute('aria-describedby'))?.textContent),
          hasUpstreamLink: links.includes('https://github.com/AsyncFuncAI/deepwiki-open'),
          hasLicenseLink: links.includes('https://github.com/AsyncFuncAI/deepwiki-open/blob/main/LICENSE'),
          desktopOrder: card.right <= next.left + 1 && next.right <= side.left + 1,
          noHorizontalScroll: document.documentElement.scrollWidth <= document.documentElement.clientWidth && panel.scrollWidth <= panel.clientWidth,
          topBarOneRow: navItems.every(r => r.top >= topBar.top - 1 && r.bottom <= topBar.bottom + 1),
        };
      })()`);

      assert.equal(opened.section, 'prompticraft');
      assert.equal(opened.panelHidden, false);
      assert.deepEqual([opened.bodyHidden, opened.barHidden], [true, true]);
      assert.equal(opened.ariaCurrent, 'page');
      assert.equal(opened.hasSoonTag, true, 'Prompticraft tiene «In arrivo» finché non esiste la release firmata');
      assert.equal(opened.statusText, 'Prompticraft · 1 app');
      assert.equal(opened.iconOk, true, 'icona Tasto E caricata');
      assert.equal(opened.prompticaLogos, 0, 'nessun logo Promptica nella sezione');
      assert.equal(opened.installAriaDisabled, true, 'Installa con un clic usa aria-disabled="true" senza disabled');
      assert.equal(opened.installDescribedBy, 'pc-install-note');
      assert.ok(opened.installReason.includes('SHA256SUMS.txt'), 'motivo di Installa leggibile in aria-describedby');
      assert.equal(opened.updatesAriaDisabled, true, 'Aggiornamenti usa aria-disabled="true" senza disabled');
      assert.ok(opened.updatesReason.length > 0, 'motivo di Aggiornamenti leggibile in aria-describedby');
      assert.equal(opened.offCount, 1, 'solo Discord presente nella colonna');
      assert.equal(opened.redditInPanel, false, 'Reddit non compare nella sezione (PRO-437)');
      assert.equal(opened.offAllAriaDisabled, true, 'Discord con aria-disabled="true", motivo e senza indirizzo');
      assert.equal(opened.hasUpstreamLink, true, 'link al repo deepwiki-open');
      assert.equal(opened.hasLicenseLink, true, 'link alla licenza MIT');
      assert.equal(opened.desktopOrder, true, 'a 1440 px: scheda, Prossima app, colonna di destra');
      assert.equal(opened.noHorizontalScroll, true, 'nessuno scorrimento orizzontale a 1440 px');
      assert.equal(opened.topBarOneRow, true, 'barra delle sezioni su una riga a 1440 px');

      // Tastiera (Tab reale): raggiunge Aggiornamenti, Installa con un clic e Discord con motivo e anello di fuoco visibile; clic/Invio non fa nulla
      await run("document.querySelector('[data-pc-tab=\"apps\"]').focus()");
      let reachedInstall = null;
      let reachedUpdates = null;
      let reachedOff = null;
      for (let step = 0; step < 25; step++) {
        await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9, nativeVirtualKeyCode: 9});
        await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9, nativeVirtualKeyCode: 9});
        const focused = await run(`(() => {
          const el = document.activeElement;
          if (!el) return null;
          const style = getComputedStyle(el);
          const desc = el.getAttribute('aria-describedby');
          return {
            isInstall: el.matches('.pc-actions .btn.solid'),
            isUpdates: el.matches('.pc-tools > .btn'),
            isOff: el.matches('.pc-off'),
            ariaDisabled: el.getAttribute('aria-disabled'),
            reason: desc ? (document.getElementById(desc)?.textContent || '') : '',
            outlineStyle: style.outlineStyle,
            outlineWidth: parseFloat(style.outlineWidth) || 0,
            focusVisible: el.matches(':focus-visible'),
          };
        })()`);
        if (focused?.isUpdates && !reachedUpdates) reachedUpdates = focused;
        if (focused?.isInstall && !reachedInstall) reachedInstall = focused;
        if (focused?.isOff && !reachedOff) reachedOff = focused;
        if (reachedUpdates && reachedInstall && reachedOff) break;
      }
      assert.ok(reachedUpdates, 'Tab raggiunge Aggiornamenti');
      assert.equal(reachedUpdates.ariaDisabled, 'true');
      assert.ok(reachedUpdates.reason.length > 0);
      assert.ok(reachedInstall, 'Tab raggiunge Installa con un clic');
      assert.equal(reachedInstall.ariaDisabled, 'true');
      assert.ok(reachedInstall.reason.includes('SHA256SUMS.txt'), 'da Tab si legge il motivo di Installa');
      assert.equal(reachedInstall.focusVisible, true);
      assert.ok(reachedInstall.outlineStyle !== 'none' && reachedInstall.outlineWidth >= 2, 'anello di fuoco visibile su Installa');
      assert.ok(reachedOff, 'Tab raggiunge Discord spento');
      assert.equal(reachedOff.ariaDisabled, 'true');
      assert.ok(reachedOff.reason.length > 0);
      assert.equal(reachedOff.focusVisible, true);
      assert.ok(reachedOff.outlineStyle !== 'none' && reachedOff.outlineWidth >= 2, 'anello di fuoco visibile su .pc-off');
      const afterInstallClick = await run(`(() => {
        const panel = document.querySelector('[data-prompticraft-panel]');
        panel.querySelector('.pc-actions .btn.solid').click();
        return {
          section: document.querySelector('.app').dataset.section,
          dialogOpen: panel.querySelector('[data-pc-info]').open,
          status: document.querySelector('footer.status > span:not([class])').textContent,
        };
      })()`);
      assert.deepEqual(afterInstallClick, {section: 'prompticraft', dialogOpen: false, status: 'Prompticraft · 1 app'});

      // Schede: clic e tastiera (ArrowRight / End / Home)
      const tabSwitch = await run(`(() => {
        const panel = document.querySelector('[data-prompticraft-panel]');
        const mineTab = panel.querySelector('[data-pc-tab="mine"]');
        mineTab.click();
        const afterMine = {
          appsHidden: panel.querySelector('[data-pc-view="apps"]').hidden,
          mineHidden: panel.querySelector('[data-pc-view="mine"]').hidden,
          commHidden: panel.querySelector('[data-pc-view="community"]').hidden,
          selected: mineTab.getAttribute('aria-selected'),
          live: panel.querySelector('[data-pc-live]').textContent,
        };
        mineTab.dispatchEvent(new KeyboardEvent('keydown', {key: 'ArrowRight', bubbles: true}));
        const afterArrow = {
          activeTab: document.activeElement?.dataset?.pcTab,
          commHidden: panel.querySelector('[data-pc-view="community"]').hidden,
        };
        document.activeElement.dispatchEvent(new KeyboardEvent('keydown', {key: 'Home', bubbles: true}));
        const afterHome = {
          activeTab: document.activeElement?.dataset?.pcTab,
          appsHidden: panel.querySelector('[data-pc-view="apps"]').hidden,
        };
        return {afterMine, afterArrow, afterHome};
      })()`);
      assert.deepEqual(
        [tabSwitch.afterMine.appsHidden, tabSwitch.afterMine.mineHidden, tabSwitch.afterMine.commHidden, tabSwitch.afterMine.selected],
        [true, false, true, 'true'],
      );
      assert.ok(tabSwitch.afterMine.live.length > 0);
      assert.deepEqual(tabSwitch.afterArrow, {activeTab: 'community', commHidden: false});
      assert.deepEqual(tabSwitch.afterHome, {activeTab: 'apps', appsHidden: false});

      // Dialogo «Vedi scheda» / «Informazioni»: si apre, mostra attribuzione e licenza, e restituisce il fuoco
      const openedInfo = await run(`(() => {
        const panel = document.querySelector('[data-prompticraft-panel]');
        const openBtn = panel.querySelector('[data-pc-sheet]');
        openBtn.click();
        const dialog = panel.querySelector('[data-pc-info]');
        const openedInfo = {
          open: dialog.open,
          focusOnClose: document.activeElement?.hasAttribute('data-pc-info-close'),
          links: [...dialog.querySelectorAll('a')].map(a => a.href),
        };
        dialog.querySelector('[data-pc-info-close]').click();
        return openedInfo;
      })()`);
      assert.equal(openedInfo.open, true);
      assert.equal(openedInfo.focusOnClose, true);
      assert.ok(openedInfo.links.includes('https://github.com/AsyncFuncAI/deepwiki-open'));
      assert.ok(openedInfo.links.includes('https://github.com/AsyncFuncAI/deepwiki-open/blob/main/LICENSE'));
      await waitFor(async () => {
        const dialogState = await run(`(() => {
          const panel = document.querySelector('[data-prompticraft-panel]');
          return {
            closed: !panel.querySelector('[data-pc-info]').open,
            focusBackOnOpener: document.activeElement === panel.querySelector('[data-pc-sheet]'),
          };
        })()`);
        assert.equal(dialogState.closed, true);
        assert.equal(dialogState.focusBackOnOpener, true);
      });

      // Versione stretta a 900 px: scheda a sinistra, attribuzione a destra, community sotto in riga, nessuno scorrimento laterale
      await send('Emulation.setDeviceMetricsOverride', {width: 900, height: 660, deviceScaleFactor: 1, mobile: false});
      await sleep(250);
      const narrow = await run(`(() => {
        const panel = document.querySelector('[data-prompticraft-panel]');
        const card = panel.querySelector('.pc-card').getBoundingClientRect();
        const sideMain = panel.querySelector('.pc-side-main').getBoundingClientRect();
        const community = panel.querySelector('.pc-side .pc-community-wrap').getBoundingClientRect();
        const topBar = document.querySelector('.top').getBoundingClientRect();
        const navItems = [...document.querySelectorAll('.sections .section-tab')].map(el => el.getBoundingClientRect());
        return {
          sideToRightOfCard: sideMain.left >= card.right - 1,
          communityBelowCard: community.top >= card.bottom - 1,
          communityBelowSide: community.top >= sideMain.bottom - 1,
          noHorizontalScroll: document.documentElement.scrollWidth <= document.documentElement.clientWidth && panel.scrollWidth <= panel.clientWidth,
          topBarOneRow: navItems.every(r => r.top >= topBar.top - 1 && r.bottom <= topBar.bottom + 1),
        };
      })()`);
      assert.equal(narrow.sideToRightOfCard, true, 'a 900 px attribuzione a destra della scheda');
      assert.equal(narrow.communityBelowCard, true, 'a 900 px community sotto la scheda');
      assert.equal(narrow.communityBelowSide, true, 'a 900 px community sotto attribuzione');
      assert.equal(narrow.noHorizontalScroll, true, 'nessuno scorrimento orizzontale a 900 px');
      assert.equal(narrow.topBarOneRow, true, 'barra delle sezioni su una riga a 900 px');

      // Con l'avviso di aggiornamento il pannello Prompticraft non si sovrappone né al banner né alla barra di stato
      const withBanner = await run(`(() => {
        const banner = document.createElement('div');
        banner.className = 'launcher-update';
        banner.textContent = 'Update available';
        document.querySelector('.top').after(banner);
        const b = banner.getBoundingClientRect();
        const p = document.querySelector('[data-prompticraft-panel]').getBoundingClientRect();
        const s = document.querySelector('footer.status').getBoundingClientRect();
        banner.remove();
        return {panelBelowBanner: p.top >= b.bottom - 1, panelAboveStatus: p.bottom <= s.top + 1, statusHeight: s.height};
      })()`);
      assert.equal(withBanner.panelBelowBanner, true);
      assert.equal(withBanner.panelAboveStatus, true);
      assert.ok(withBanner.statusHeight >= 20);

      // Tornando ad App si ripristina il testo della barra di stato
      await run("document.querySelector('[data-section-tab=\"app\"]').click()");
      await sleep(250);
      const restoredStatus = await run("document.querySelector('footer.status > span:not([class])').textContent");
      assert.equal(restoredStatus, initialStatus);
    });
  });
}
