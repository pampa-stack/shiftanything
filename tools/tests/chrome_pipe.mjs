import {StringDecoder} from 'node:string_decoder';

// CDP's supported pipe transport lets a sandboxed Chrome render our local test
// responses without opening a DevTools listener or making network connections.
export function chromePipe(browser) {
  let next = 0;
  let buffer = '';
  const decoder = new StringDecoder('utf8');
  const pending = new Map();
  const listeners = new Map();
  browser.stdio[4].on('data', chunk => {
    buffer += decoder.write(chunk);
    let end;
    while ((end = buffer.indexOf('\0')) >= 0) {
      const message = JSON.parse(buffer.slice(0, end));
      buffer = buffer.slice(end + 1);
      if (message.id) {
        const request = pending.get(message.id);
        if (request) {
          pending.delete(message.id);
          clearTimeout(request.timer);
          request.resolve(message);
        }
      } else {
        listeners.get(message.sessionId)?.(message);
      }
    }
  });
  for (const fd of [3, 4]) browser.stdio[fd].on('error', () => {}); // closeChromeProfile terminates the pipe too.
  const send = (method, params = {}, sessionId) => new Promise((resolve, reject) => {
    const id = ++next;
    const timer = setTimeout(() => { pending.delete(id); reject(new Error(`Chrome pipe timeout: ${method}`)); }, 180000);
    pending.set(id, {resolve, reject, timer});
    browser.stdio[3].write(JSON.stringify({id, method, params, ...(sessionId ? {sessionId} : {})}) + '\0');
  });
  browser.on('exit', () => {
    for (const request of pending.values()) {
      clearTimeout(request.timer);
      request.reject(new Error('Chrome exited while a CDP request was pending'));
    }
    pending.clear();
  });
  return {
    send,
    async page(origin) {
      const target = await send('Target.createTarget', {url: 'about:blank'});
      const targetId = target.result.targetId;
      const attached = await send('Target.attachToTarget', {targetId, flatten: true});
      const sessionId = attached.result.sessionId;
      const session = (method, params = {}) => send(method, params, sessionId);
      listeners.set(sessionId, async message => {
        if (message.method !== 'Fetch.requestPaused') return;
        const {requestId, request} = message.params;
        try {
          if (!request.url.startsWith(origin + '/')) throw new Error('Only the local test server is allowed');
          const response = await fetch(request.url, {method: request.method,
            ...(request.postData ? {body: request.postData} : {})});
          await session('Fetch.fulfillRequest', {requestId, responseCode: response.status,
            responseHeaders: [{name: 'Content-Type', value: response.headers.get('Content-Type') || 'application/octet-stream'}],
            body: Buffer.from(await response.arrayBuffer()).toString('base64')});
        } catch {
          // A closed target can still have an in-flight fixture response.
          // Its session was removed by close(); do not send another command during shutdown.
          if (!listeners.has(sessionId)) return;
          await session('Fetch.failRequest', {requestId, errorReason: 'BlockedByClient'});
        }
      });
      await session('Fetch.enable', {patterns: [{urlPattern: '*'}]});
      return {send: session, close: async () => {
        listeners.delete(sessionId);
        await send('Target.closeTarget', {targetId});
      }};
    },
  };
}
