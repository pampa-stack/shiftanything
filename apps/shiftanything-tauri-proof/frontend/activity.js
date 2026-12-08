// What an app's card, its detail panel and the Manage list say about the last operation on it. The native engine
// writes one result per app (`snapshot.inventory.results['app:<id>']`); this turns it into a sentence in the page's
// language. The same code runs in the page and in tools/tests/test_scheda.mjs.
(() => {
  // Rust: PERMISSION_DECLINED, as `cancelled: permission declined` once the job has reported it.
  const permissionDeclined = 'cancelled: permission declined';
  const MAX_REASON = 140;

  // The engine's reason after "failed: ": first line only, no final full stop, never more than MAX_REASON characters.
  function failureReason(detail) {
    const line = detail.replace(/^failed:\s*/, '').split('\n')[0].trim().replace(/\.$/, '');
    return line.length > MAX_REASON ? line.slice(0, MAX_REASON - 1).trimEnd() + '…' : line;
  }

  // `progressLabel(progress)` is the page's sentence for a running job.
  function create({it, progressLabel}) {
    const declinedLabel = it ? 'Annullata: Windows non ha avuto il permesso. Nulla è cambiato.' : 'Cancelled: Windows didn’t get permission. Nothing was changed.';
    function appActivity(snapshot, id) {
      const live = progressLabel(snapshot.progress[id]);
      if (live) return {label: live};
      const detail = snapshot.inventory.results['app:' + id];
      if (!detail) return {};
      // The native installer returns this before touching the running app's files.
      if (/^failed: (?:.+ is running\. Quit it, then try again\.|App is still open\.)/.test(detail)) {
        return {label: it ? 'App aperta. Chiudila e riprova.' : 'App is open. Quit it and try again.', detail, blocked: true};
      }
      // The native engine watches an app's first seconds after Open (CLOSED_AT_STARTUP in Rust).
      const closed = /closed right after it started \((exit code|signal) (-?\d+)\)\.(?: It said:\n([\s\S]*))?$/.exec(detail);
      if (closed) {
        const how = closed[1] === 'signal' ? (it ? `segnale ${closed[2]}` : `signal ${closed[2]}`) : (it ? `codice di uscita ${closed[2]}` : `exit code ${closed[2]}`);
        const short = it ? 'Si è chiusa subito dopo l’avvio.' : 'It closed right after starting.';
        const said = (closed[3] || '').split('\n').join(' · ');
        const more = said ? (it ? ` Messaggio dell’app: ${said}` : ` The app said: ${said}`)
          : (it ? ' Controlla i requisiti nella scheda dell’app.' : ' Check the requirements on the app’s page.');
        return {label: `${short.slice(0, -1)} (${how}).${more}`, short, detail, blocked: true};
      }
      // Windows didn't get permission (PERMISSION_DECLINED in Rust): the card says so, because the
      // button goes back to Install and nothing else would tell the person nothing changed (#66).
      if (detail === permissionDeclined) return {label: declinedLabel, detail, notice: true};
      // An install, update or removal that did not work (#82): the card gives the engine's reason, so the
      // button going back to Install, Update or Open is not read as success. The next job replaces this result.
      if (detail.startsWith('failed:')) {
        const reason = failureReason(detail);
        const label = reason ? (it ? `Non riuscita: ${reason}` : `Failed: ${reason}`) : (it ? 'Operazione non riuscita' : 'Action failed');
        return {label, detail, failed: true};
      }
      let label;
      if (detail === 'cancelled') label = it ? 'Operazione annullata' : 'Action cancelled';
      else if (detail.startsWith('installed; could not open:')) label = it ? 'Installata. Apertura non riuscita.' : 'Installed. Could not open.';
      else if (detail.startsWith('updated; could not reopen:')) label = it ? 'Aggiornata. Riapertura non riuscita.' : 'Updated. Could not reopen.';
      else if (detail === 'completed: app updated and reopened') label = it ? 'Aggiornata e riaperta' : 'Updated and reopened';
      else if (detail.startsWith('completed:')) label = it ? 'Operazione completata' : 'Action completed';
      else if (detail.startsWith('rejected:')) label = it ? 'Operazione rifiutata' : 'Action rejected';
      else label = it ? 'Operazione non riuscita' : 'Action failed';
      return {label, detail};
    }
    // What the card writes under its button: the app's own news (open, closed at start, permission, failure), else
    // why the button is not available.
    function cardMessage(activity, fallback) {
      return activity.blocked || activity.notice || activity.failed ? (activity.short || activity.label) : fallback;
    }
    // A verified app whose card moved to a version nobody proved (#385): said in plain words, on the badge and in the detail.
    // `proof` is the inventory entry's `verified_proof`; nothing to say when the app was proven on the version it shows.
    function proofNote(proof) {
      if (!proof || proof.state === 'current') return undefined;
      if (proof.state === 'earlier') {
        return it ? `Verificata sulla versione ${proof.proven}, la versione attuale non è ancora provata.`
          : `Verified on version ${proof.proven}; the current version is not proven yet.`;
      }
      return it ? 'Verificata, ma non si sa su quale versione: la versione attuale non è ancora provata.'
        : 'Verified, but it is not known on which version: the current version is not proven yet.';
    }
    return {appActivity, cardMessage, proofNote};
  }

  window.shiftActivity = {create, permissionDeclined};
})();
