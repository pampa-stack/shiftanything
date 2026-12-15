/* One-click installation of AI catalog entries (#211): the «dove installare» window (Doop board 04, specs/sezioni-nuove/DESIGN.md).
   The card button is drawn by the page generator (ai_pagine.py); this module owns its states and the dialog. Every write goes
   through the registered Rust commands of src/ai_install.rs — deterministic, with a backup copy, never an agent. The dialog is
   the confirmation the design asks for: nothing installs from a single click on the card. Data (names, paths) is written as
   text, never as markup; the static structure below is our own words, like native.js's confirmation. */
(() => {
  const invoke = window.__TAURI__.core.invoke;
  const it = document.documentElement.lang === 'it';
  const status = document.querySelector('.status > span');
  const W = it ? {
    title: 'Dove installare', manage: 'Gestisci', where: 'Dove installarlo', project: 'In un progetto',
    global: 'Globale, in tutti i progetti', choose: 'Scegli cartella', folder: 'Percorso della cartella',
    wherePut: 'Dove metterla', programs: 'In quali programmi', found: 'Trovato', notFound: 'Non trovato',
    what: 'Cosa succede', install: 'Installa', installIn: 'Installa in', installGlobal: 'Installa globale',
    installed: 'Installato · Gestisci', cancel: 'Annulla', remove: 'Rimuovi', undo: 'Annulla ultima scrittura',
    open: 'Apri', done: 'Fatto', noPrograms: 'Installa prima uno di questi programmi', chooseFirst: 'Scegli una cartella',
    notWritable: 'La cartella non è scrivibile', readOnly: 'Prova di sola lettura',
    temporary: 'Azione nel profilo temporaneo.', backup: 'Copia di riserva prima di ogni scrittura; puoi annullare.',
    env: 'Variabili', envNote: 'restano segnaposto: imposta i valori nel tuo ambiente. Nessun segreto viene scritto.',
    writes: 'scrive', copies: 'copia le cartelle skill in', clones: 'Clona', into: 'in',
    installedMsg: 'installato', removedMsg: 'rimosso', undoneMsg: 'scrittura annullata', openedMsg: 'cartella aperta',
    liveInstalled: 'Installato', liveGone: 'Non più presente', liveConflict: 'Voce diversa, non toccata',
    conflictNote: 'una voce con lo stesso nome c’è già e non viene toccata', soon: 'Installa · in arrivo',
    failed: 'Installazione non riuscita', working: 'Installazione in corso…', removing: 'Eliminazione in corso…',
    update: 'Aggiorna', updated: 'Aggiornato', updateManage: 'Aggiorna · Gestisci', delete: 'Elimina', updateMsg: 'aggiornato',
    deleteWarn: 'La cartella viene cancellata con tutto quello che contiene, compresi i file che hai aggiunto o cambiato',
    statesFailed: 'Non si possono leggere gli aggiornamenti disponibili',
    noCommand: 'Questa voce non ha un comando da installare',
    nothingToUpdate: 'Niente da aggiornare: il programma non ha installato nulla qui',
    nothingToRemove: 'Niente da togliere: il programma non ha installato nulla qui',
    nothingToUndo: 'Niente da annullare: il programma non ha installato nulla qui',
    folderGone: 'La cartella installata non c’è più',
    badFolder: 'La cartella non va bene: deve esistere ed essere dentro la tua cartella home',
    fetches: 'Scarica', atTag: 'al tag', unverified: 'Codice non verificato da noi: l’hash dice che i byte sono quelli del tag, non che il codice sia sicuro.',
    updateFrom: 'Aggiorna la cartella', updateTo: 'al tag', replaced: 'Se hai aggiunto, cambiato o tolto file, l’aggiornamento rifiuta: rimetti la cartella come l’hai installata e riprova.',
    installedTag: 'tag installato', working2: 'Aggiornamento in corso…', noPin: 'Questa Repo non ha un tag fisso con hash controllato: non si installa.',
  } : {
    title: 'Where to install', manage: 'Manage', where: 'Where to install it', project: 'In a project',
    global: 'Global, in every project', choose: 'Choose folder', folder: 'Folder path',
    wherePut: 'Where to put it', programs: 'In which apps', found: 'Found', notFound: 'Not found',
    what: 'What happens', install: 'Install', installIn: 'Install in', installGlobal: 'Install globally',
    installed: 'Installed · Manage', cancel: 'Cancel', remove: 'Remove', undo: 'Undo last write',
    open: 'Open', done: 'Done', noPrograms: 'Install one of these apps first', chooseFirst: 'Choose a folder',
    notWritable: 'The folder is not writable', readOnly: 'Read-only proof',
    temporary: 'Action in the temporary profile.', backup: 'Backup copy before every write; you can undo.',
    env: 'Variables', envNote: 'stay placeholders: set the values in your environment. No secret is written.',
    writes: 'writes', copies: 'copies the skill folders into', clones: 'Clones', into: 'into',
    installedMsg: 'installed', removedMsg: 'removed', undoneMsg: 'write undone', openedMsg: 'folder opened',
    liveInstalled: 'Installed', liveGone: 'No longer there', liveConflict: 'Different entry, left unchanged',
    conflictNote: 'an entry with the same name is already there and is left unchanged', soon: 'Install · coming soon',
    failed: 'Installation failed', working: 'Installing…', removing: 'Deleting…',
    update: 'Update', updated: 'Up to date', updateManage: 'Update · Manage', delete: 'Delete', updateMsg: 'updated',
    deleteWarn: 'The folder is deleted with everything inside it, including files you added or changed',
    statesFailed: 'Available updates cannot be read',
    noCommand: 'This entry has no command to install',
    nothingToUpdate: 'Nothing to update: the launcher installed nothing here',
    nothingToRemove: 'Nothing to remove: the launcher installed nothing here',
    nothingToUndo: 'Nothing to undo: the launcher installed nothing here',
    folderGone: 'The installed folder is no longer there',
    badFolder: 'The folder is not usable: it must exist inside your home folder',
    fetches: 'Downloads', atTag: 'at tag', unverified: 'Code not verified by us: the hash says the bytes are the tag’s, not that the code is safe.',
    updateFrom: 'Updates the folder', updateTo: 'to tag', replaced: 'If you added, changed or removed files, the update refuses: put the folder back as installed and try again.',
    installedTag: 'installed tag', working2: 'Updating…', noPin: 'This repository has no fixed tag with a checked hash: it is not installed.',
  };
  const setText = (element, value) => { if (element && element.textContent !== value) element.textContent = value; };
  // Backend errors arrive in English; the bar and the dialog show them through this
  // dictionary, like every other text. Unknown errors are shown as they are.
  const backendErrors = [
    ['Read-only proof', W.readOnly],
    ['choose a folder for the repository first', W.chooseFirst],
    ['choose a project folder first', W.chooseFirst],
    ['choose at least one program this entry works with', W.noPrograms],
    ['this MCP entry has no command', W.noCommand],
    ['no fixed tag with a checked hash', W.noPin],
    ['nothing the launcher installed here to update', W.nothingToUpdate],
    ['nothing the launcher installed here to remove', W.nothingToRemove],
    ['nothing the launcher installed here to undo', W.nothingToUndo],
    ['the recorded clone path is not a directory', W.folderGone],
    ['the clone folder is no longer there', W.folderGone],
    ['the project folder must be an absolute path', W.badFolder],
    ['the project folder is not a directory', W.badFolder],
    ['the project folder must be inside', W.badFolder],
  ];
  const backendText = raw => {
    const text = String(raw ?? '');
    const hit = backendErrors.find(([fragment]) => text.includes(fragment));
    return hit ? hit[1] : text;
  };
  const folderName = path => (path || '').split('/').filter(Boolean).pop() || path;

  // The dialog is built once, like native.js's confirmation; data goes in as text.
  const dialog = document.createElement('dialog');
  dialog.className = 'ai-install-dialog';
  dialog.setAttribute('aria-labelledby', 'ai-install-title');
  dialog.innerHTML = `<form method="dialog">
    <h2 id="ai-install-title"></h2>
    <p class="ai-install-error" role="alert" hidden></p>
    <fieldset class="ai-install-scope"><legend></legend>
      <label><input type="radio" name="ai-scope" value="project"><span></span></label>
      <div class="ai-install-folder" hidden>
        <input type="text" class="ai-install-path" spellcheck="false">
        <button type="button" class="btn ai-install-choose"></button>
        <p class="ai-install-folder-error" role="alert" hidden></p>
      </div>
      <label><input type="radio" name="ai-scope" value="global"><span></span></label>
    </fieldset>
    <fieldset class="ai-install-programs"><legend></legend><div class="ai-install-tools"></div>
      <p class="ai-install-noprograms" hidden></p>
    </fieldset>
    <p class="ai-install-env" hidden></p>
    <div class="ai-install-what"><div class="h"></div><p data-ai-summary></p></div>
    <div class="ai-install-recorded" hidden><div class="h"></div><div data-ai-records></div></div>
    <div class="ai-install-decision">
      <button type="button" class="btn" data-ai-cancel></button>
      <button type="button" class="btn solid" data-ai-confirm></button>
    </div>
  </form>`;
  document.body.append(dialog);
  const el = selector => dialog.querySelector(selector);
  const title = el('#ai-install-title');
  const errorBox = el('.ai-install-error');
  const scopeBox = el('.ai-install-scope');
  const folderRow = el('.ai-install-folder');
  const pathInput = el('.ai-install-path');
  const folderError = el('.ai-install-folder-error');
  const programsBox = el('.ai-install-programs');
  const toolsBox = el('.ai-install-tools');
  const noPrograms = el('.ai-install-noprograms');
  const envNote = el('.ai-install-env');
  const summary = el('[data-ai-summary]');
  const recordedBox = el('.ai-install-recorded');
  const recordsList = el('[data-ai-records]');
  const cancelButton = el('[data-ai-cancel]');
  const confirmButton = el('[data-ai-confirm]');
  el('.ai-install-scope legend').textContent = W.where;
  el('.ai-install-programs legend').textContent = W.programs;
  el('.ai-install-what .h').textContent = W.what;
  el('.ai-install-recorded .h').textContent = W.manage;
  scopeBox.querySelector('input[value="project"] + span').textContent = W.project;
  scopeBox.querySelector('input[value="global"] + span').textContent = W.global;
  pathInput.setAttribute('aria-label', W.folder);
  el('.ai-install-choose').textContent = W.choose;
  cancelButton.textContent = W.cancel;
  noPrograms.textContent = W.noPrograms;

  let current = null;      // the overview of the open entry
  let opener = null;       // the card button to return focus to
  let busy = false;
  // The project folder chosen for a repository is kept across restarts (the webview's own storage); storage can be
  // unavailable, and then it is only remembered until the window closes.
  const STORE = 'shiftanything.ai.project';
  const recall = () => { try { return window.localStorage.getItem(STORE) || ''; } catch { return ''; } };
  // An absolute folder path only: the backend refuses the rest, so it is never kept.
  const looksValidFolder = folder => typeof folder === 'string' && (/^\//.test(folder.trim()) || /^[A-Za-z]:[\\/]/.test(folder.trim()));
  // The remembered folder can be forgotten: an empty field removes it, and typed text is kept
  // only when it looks like a folder, so `~` never reopens every window on a backend error.
  const remember = folder => {
    try {
      const trimmed = (folder || '').trim();
      if (!trimmed) window.localStorage.removeItem(STORE);
      else if (looksValidFolder(trimmed)) window.localStorage.setItem(STORE, trimmed);
    } catch { /* not kept */ }
  };
  const sanitizeRecall = () => { const saved = recall().trim(); return looksValidFolder(saved) ? saved : ''; };
  let lastProject = sanitizeRecall(); // remembered for the next «In un progetto»
  let updating = null;     // the recorded repository folder an «Aggiorna» confirmation is about
  let deleting = null;     // the recorded repository folder an «Elimina» confirmation is about
  let notice = '';         // the backend's own verdict of the last Aggiorna, kept in the dialog
  const names = new Map(); // entry id -> name, for the card buttons

  const scope = () => current?.kind === 'repo' ? 'project' : (dialog.querySelector('input[name="ai-scope"]:checked')?.value || 'project');
  const project = () => scope() === 'project' ? (pathInput.value.trim() || null) : null;
  const checkedTools = () => [...toolsBox.querySelectorAll('input[data-ai-tool]:checked')].map(input => input.dataset.aiTool);

  function fail(message) {
    errorBox.hidden = !message;
    setText(errorBox, message || '');
  }

  function confirmState() {
    if (!current) return;
    if (updating) {
      confirmButton.disabled = busy || !current.lifecycle_enabled;
      confirmButton.title = current.lifecycle_enabled ? W.update : W.readOnly;
      setText(confirmButton, busy ? W.working2 : `${W.update} · ${current.pin?.tag || ''}`);
      return;
    }
    if (deleting) {
      confirmButton.disabled = busy || !current.lifecycle_enabled;
      confirmButton.title = current.lifecycle_enabled ? W.delete : W.readOnly;
      setText(confirmButton, busy ? W.removing : W.delete);
      return;
    }
    let reason = '';
    if (!current.lifecycle_enabled) reason = W.readOnly;
    else if (current.kind === 'repo' && !current.pin) reason = W.noPin;
    else if (current.kind !== 'repo' && !current.tools.some(tool => tool.found)) reason = W.noPrograms;
    else if (current.kind !== 'repo' && checkedTools().length === 0) reason = W.noPrograms;
    else if (scope() === 'project' && !project()) reason = W.chooseFirst;
    else if (scope() === 'project' && current.project_ok === false) reason = W.notWritable;
    confirmButton.disabled = Boolean(reason) || busy;
    confirmButton.title = reason || confirmButton.textContent;
    if (reason) confirmButton.setAttribute('aria-describedby', 'ai-install-confirm-reason');
    else confirmButton.removeAttribute('aria-describedby');
    let reasonNode = el('#ai-install-confirm-reason');
    if (reason && !reasonNode) {
      reasonNode = document.createElement('span');
      reasonNode.id = 'ai-install-confirm-reason';
      reasonNode.className = 'sr-only';
      dialog.append(reasonNode);
    }
    if (reasonNode) reasonNode.textContent = reason;
    const destination = scope() === 'project' ? `${W.installIn} ${folderName(project()) || '…'}` : W.installGlobal;
    setText(confirmButton, busy ? W.working : destination);
  }

  function paintSummary() {
    if (!current) return;
    const parts = [];
    // The last Aggiorna verdict stays in the dialog: the footer bar is shared with the page
    // and another script can overwrite it, while here it stays until the window closes.
    if (notice && !updating && !deleting) parts.push(notice);
    if (updating) {
      parts.push(`${W.updateFrom} ${updating.path} ${W.updateTo} ${current.pin?.tag || ''} (SHA-256 ${current.pin?.sha256 || ''}).`, W.replaced, W.unverified);
    } else if (deleting) {
      parts.push(`${W.delete}: ${deleting.path}.`, W.deleteWarn);
    } else if (current.kind === 'repo') {
      const pin = current.pin;
      parts.push(`${pin ? W.fetches : W.clones} ${current.repo}${pin ? ` ${W.atTag} ${pin.tag} (SHA-256 ${pin.sha256})` : ''} ${W.into} ${project() || '…'}.`);
      if (pin) parts.push(W.unverified);
    } else {
      const verb = current.kind === 'skill' ? W.copies : W.writes;
      for (const id of checkedTools()) {
        const tool = current.tools.find(candidate => candidate.id === id);
        if (tool) parts.push(`${tool.name}: ${verb} ${tool.file}.`);
      }
      if (current.kind === 'mcp') parts.push(W.backup);
    }
    if (current.isolated_profile) parts.push(W.temporary);
    setText(summary, parts.join(' '));
    const env = current.env || [];
    envNote.hidden = env.length === 0;
    if (env.length) setText(envNote, `${W.env}: ${env.join(', ')} — ${W.envNote}`);
  }

  function paintTools() {
    if (!current) return;
    const previous = new Map([...toolsBox.querySelectorAll('input[data-ai-tool]')].map(input => [input.dataset.aiTool, input.checked]));
    toolsBox.replaceChildren(...current.tools.map(tool => {
      const label = document.createElement('label');
      label.className = 'ai-install-tool';
      const input = document.createElement('input');
      input.type = 'checkbox';
      input.dataset.aiTool = tool.id;
      input.disabled = !tool.found;
      input.checked = tool.found && (previous.has(tool.id) ? previous.get(tool.id) : true);
      const name = document.createElement('span');
      name.textContent = tool.name;
      const state = document.createElement('em');
      state.className = 'ai-install-tool-state';
      state.textContent = tool.found ? (tool.state === 'installed' ? W.liveInstalled : tool.state === 'conflict' ? W.conflictNote : W.found) : W.notFound;
      if (!tool.found) label.classList.add('is-off');
      label.append(input, name, state);
      input.addEventListener('change', () => { paintSummary(); confirmState(); });
      return label;
    }));
    const noneFound = current.tools.length > 0 && !current.tools.some(tool => tool.found);
    noPrograms.hidden = !noneFound;
    programsBox.hidden = current.kind === 'repo' || current.tools.length === 0;
  }

  function paintRecords() {
    if (!current) return;
    const records = current.recorded || [];
    recordedBox.hidden = records.length === 0;
    recordsList.replaceChildren(...records.map(view => {
      const row = document.createElement('div');
      row.className = 'ai-install-record';
      const text = document.createElement('span');
      const toolName = view.tool ? (current.tools.find(tool => tool.id === view.tool)?.name || view.tool) : '';
      const live = view.live === 'installed' ? W.liveInstalled : view.live === 'conflict' ? W.liveConflict : W.liveGone;
      const tag = view.tag ? ` · ${W.installedTag} ${view.tag}` : '';
      text.textContent = `${toolName ? toolName + ' · ' : ''}${view.scope === 'project' ? (view.project || '') : W.global} · ${view.path}${tag} · ${live}`;
      row.append(text);
      if (view.kind === 'repo') {
        const open = document.createElement('button');
        open.type = 'button'; open.className = 'btn'; open.textContent = W.open;
        open.disabled = view.live !== 'installed';
        open.addEventListener('click', () => run(() => invoke('ai_open_folder', {entryId: current.entry}), W.openedMsg));
        row.append(open);
        // Aggiorna asks first (it refuses when the folder's files changed); Elimina asks first too.
        const refresh = document.createElement('button');
        refresh.type = 'button'; refresh.className = 'btn';
        // «Aggiorna» only for a present folder of ours with a recorded hash that is behind the
        // pin. A 0.28/0.29 clone without a hash or a vanished folder never offers it, and
        // «Aggiornato» is said only for a present folder that is truly current.
        const canUpdate = Boolean(view.update && view.tag && view.sha256) && view.live === 'installed' && Boolean(current.pin);
        const isCurrent = !view.update && view.live === 'installed' && view.tag && view.sha256;
        refresh.textContent = isCurrent ? W.updated : W.update;
        refresh.disabled = !canUpdate;
        refresh.addEventListener('click', () => { updating = view; paint(); confirmButton.focus(); });
        row.append(refresh);
        const erase = document.createElement('button');
        erase.type = 'button'; erase.className = 'btn'; erase.textContent = W.delete;
        erase.disabled = view.live === 'conflict';
        erase.title = view.live === 'conflict' ? W.conflictNote : W.delete;
        erase.addEventListener('click', () => { deleting = view; paint(); confirmButton.focus(); });
        row.append(erase);
      } else {
        const remove = document.createElement('button');
        remove.type = 'button'; remove.className = 'btn'; remove.textContent = W.remove;
        // A record whose file is gone can still be cleaned up; a conflicting one is not ours.
        remove.disabled = view.live === 'conflict';
        remove.title = view.live === 'conflict' ? W.conflictNote : W.remove;
        remove.addEventListener('click', () => run(() => invoke('ai_remove', {entryId: current.entry, tool: view.tool, scope: view.scope, project: view.project}), W.removedMsg));
        row.append(remove);
        if (view.kind === 'mcp' && view.live === 'installed') {
          const undo = document.createElement('button');
          undo.type = 'button'; undo.className = 'btn'; undo.textContent = W.undo;
          undo.addEventListener('click', () => run(() => invoke('ai_undo', {entryId: current.entry, tool: view.tool, scope: view.scope, project: view.project}), W.undoneMsg));
          row.append(undo);
        }
      }
      return row;
    }));
  }

  function paint() {
    if (!current) return;
    const installed = (current.recorded || []).some(view => view.live === 'installed');
    setText(title, `${installed ? W.manage : W.title} · ${current.name}`);
    // A repo clone has no scope choice: the folder row stays, the radios go.
    for (const label of scopeBox.querySelectorAll('label')) label.hidden = current.kind === 'repo';
    scopeBox.querySelector('legend').textContent = current.kind === 'repo' ? W.wherePut : W.where;
    folderRow.hidden = current.kind !== 'repo' && scope() !== 'project';
    const folderBad = scope() === 'project' && current.project_ok === false;
    folderError.hidden = !folderBad;
    setText(folderError, folderBad ? W.notWritable : '');
    paintTools();
    paintSummary();
    paintRecords();
    // While an update or a deletion is being confirmed, only the question and its two buttons are left.
    scopeBox.hidden = Boolean(updating || deleting);
    if (updating || deleting) { programsBox.hidden = true; recordedBox.hidden = true; }
    setText(cancelButton, W.cancel);
    confirmState();
  }

  async function refreshOverview(entryId) {
    current = await invoke('ai_install_overview', {entryId, project: project()});
    names.set(entryId, current.name);
    paint();
  }

  async function openDialog(entryId, button) {
    opener = button;
    notice = '';
    fail('');
    pathInput.value = lastProject;
    dialog.querySelector('input[name="ai-scope"][value="project"]').checked = true;
    // A fresh opening starts from the found programs checked; only a refresh inside the same
    // dialog keeps the user's checks.
    toolsBox.replaceChildren();
    try {
      await refreshOverview(entryId);
    } catch (error) {
      current = null;
      setText(title, W.failed);
      fail(backendText(error));
      setText(summary, '');
      confirmButton.disabled = true;
    }
    if (!dialog.open) dialog.showModal();
  }

  async function run(work, message) {
    if (busy) return;
    busy = true;
    confirmState();
    fail('');
    try {
      const outcome = await work();
      const errors = outcome?.errors || [];
      if (errors.length) fail(`${W.failed}: ${errors.map(backendText).join(' · ')}`);
      if (message && !errors.length) {
        // The backend's own verdict wins over a plain message: an update that kept
        // `.shiftanything-old-*` says where, and its notes are shown too. The footer
        // bar is shared with the page, so the dialog keeps the verdict too.
        const state = typeof outcome?.state === 'string' ? outcome.state : '';
        const notes = Array.isArray(outcome?.notes) ? outcome.notes : [];
        setText(status, `${current?.name || ''} · ${[state || message, ...notes].filter(Boolean).join(' · ')}`);
      }
      if (current) await refreshOverview(current.entry);
      await refreshStates();
      return outcome || null;
    } catch (error) {
      const message = backendText(error);
      fail(message);
      setText(status, message);
      return null;
    } finally {
      busy = false;
      confirmState();
    }
  }

  confirmButton.addEventListener('click', () => {
    if (!current || confirmButton.disabled) return;
    if (updating) {
      const target = updating;
      run(() => invoke('ai_update', {entryId: current.entry, project: target.project}), W.updateMsg).then(outcome => {
        updating = null;
        const state = typeof outcome?.state === 'string' ? outcome.state : '';
        const notes = Array.isArray(outcome?.notes) ? outcome.notes : [];
        if (state || notes.length) notice = [state, ...notes].filter(Boolean).join(' · ');
        if (current) paint();
        refreshStates();
      });
      return;
    }
    if (deleting) {
      const target = deleting;
      run(() => invoke('ai_remove', {entryId: current.entry, tool: null, scope: target.scope, project: target.project}), W.removedMsg).then(() => { deleting = null; if (current) paint(); refreshStates(); });
      return;
    }
    const args = {entryId: current.entry, scope: scope(), project: project(), tools: checkedTools()};
    run(() => invoke('ai_install', args), W.installedMsg).then(() => {
      // A clean install closes the window; the card button now says «Installato · Gestisci».
      if (!errorBox.hidden || !current) return;
      if ((current.recorded || []).some(view => view.live === 'installed')) dialog.close();
    });
  });
  cancelButton.addEventListener('click', () => { if (updating || deleting) { updating = null; deleting = null; paint(); } else dialog.close(); });
  // Enter in the path field confirms the path, it does not submit the dialog closed.
  dialog.querySelector('form').addEventListener('submit', event => event.preventDefault());
  dialog.addEventListener('cancel', event => { event.preventDefault(); if (updating || deleting) { updating = null; deleting = null; paint(); } else dialog.close(); });
  dialog.addEventListener('close', () => { current = null; updating = null; deleting = null; notice = ''; opener?.focus({preventScroll: true}); opener = null; });
  el('.ai-install-choose').addEventListener('click', async () => {
    try {
      const folder = await invoke('ai_choose_folder');
      if (folder) {
        pathInput.value = folder;
        lastProject = folder;
        remember(folder);
        if (current) await refreshOverview(current.entry);
      }
    } catch (error) { fail(backendText(error)); }
  });
  pathInput.addEventListener('change', () => {
    lastProject = pathInput.value.trim();
    remember(lastProject);
    if (current) refreshOverview(current.entry).catch(error => fail(backendText(error)));
  });
  for (const radio of dialog.querySelectorAll('input[name="ai-scope"]')) {
    radio.addEventListener('change', () => {
      folderRow.hidden = scope() !== 'project';
      if (current) refreshOverview(current.entry).catch(error => fail(backendText(error)));
    });
  }

  // The card buttons: «Installa» becomes «Installato · Gestisci» when a recorded install is live.
  async function refreshStates() {
    let states;
    let behind = {};
    try { states = await invoke('ai_install_states'); } catch { return; }
    try { behind = (await invoke('ai_update_states')) || {}; } catch { behind = {}; setText(status, W.statesFailed); }
    for (const button of document.querySelectorAll('[data-ai-install][data-ai-kind]')) {
      const installed = Boolean(states[button.dataset.aiInstall]);
      const name = names.get(button.dataset.aiInstall) || button.dataset.aiName || button.dataset.aiInstall;
      const text = installed ? (behind[button.dataset.aiInstall] ? W.updateManage : W.installed) : W.install;
      setText(button, text);
      button.setAttribute('aria-label', `${text} · ${name}`);
      button.classList.toggle('ai-installed', installed);
      button.disabled = false;
    }
  }

  document.addEventListener('click', event => {
    const button = event.target.closest('[data-ai-install]');
    if (!button || button.disabled || !button.dataset.aiKind) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    openDialog(button.dataset.aiInstall, button);
  }, true);

  // Refresh when the AI section becomes visible (the bar flips it) and once at start.
  const sectionRoot = document.querySelector('.app');
  if (sectionRoot) {
    new MutationObserver(() => { if (sectionRoot.dataset.section === 'ai') refreshStates(); })
      .observe(sectionRoot, {attributes: true, attributeFilter: ['data-section']});
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', refreshStates, {once: true});
  else refreshStates();
})();