// Prompticraft (#214). Off buttons use aria-disabled="true" (no disabled) so keyboard Tab reaches
// them and reads their aria-describedby reason; ExplainCraft has no signed release with SHA256SUMS.txt (#215).
(() => {
  const panel = document.querySelector('[data-prompticraft-panel]');
  if (!panel) return;
  panel.addEventListener('click', event => {
    if (event.target.closest('[aria-disabled="true"]')) event.preventDefault();
  });
  const tabs = [...panel.querySelectorAll('[data-pc-tab]')];
  const views = {
    apps: panel.querySelector('[data-pc-view="apps"]'),
    mine: panel.querySelector('[data-pc-view="mine"]'),
    community: panel.querySelector('[data-pc-view="community"]'),
  };
  const dialog = panel.querySelector('[data-pc-info]');
  const live = panel.querySelector('[data-pc-live]');
  let opener = null;

  function show(name) {
    for (const tab of tabs) {
      const on = tab.dataset.pcTab === name;
      tab.classList.toggle('on', on);
      tab.setAttribute('aria-selected', on ? 'true' : 'false');
      tab.tabIndex = on ? 0 : -1;
    }
    for (const [key, view] of Object.entries(views)) {
      if (view) view.hidden = key !== name;
    }
    const tab = tabs.find(item => item.dataset.pcTab === name);
    if (live && tab) live.textContent = tab.textContent;
  }

  for (const tab of tabs) {
    tab.addEventListener('click', () => {
      show(tab.dataset.pcTab);
      tab.focus();
    });
    tab.addEventListener('keydown', event => {
      if (!['ArrowRight', 'ArrowLeft', 'Home', 'End'].includes(event.key)) return;
      event.preventDefault();
      const at = tabs.indexOf(tab);
      const next = event.key === 'End' ? tabs.at(-1) : event.key === 'Home' ? tabs[0]
        : tabs[(at + (event.key === 'ArrowRight' ? 1 : tabs.length - 1)) % tabs.length];
      show(next.dataset.pcTab);
      next.focus();
    });
  }

  panel.querySelector('[data-pc-sheet]')?.addEventListener('click', event => {
    if (!dialog || typeof dialog.showModal !== 'function') return;
    opener = event.currentTarget;
    dialog.showModal();
    dialog.querySelector('[data-pc-info-close]')?.focus();
  });
  dialog?.querySelector('[data-pc-info-close]')?.addEventListener('click', () => dialog.close());
  dialog?.addEventListener('close', () => opener?.focus());
})();
