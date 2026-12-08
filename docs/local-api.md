# Local API

Sh*ftAnything can be driven by any local agent or script through an HTTP API on `127.0.0.1:47615`. It is off by default.

## Switch it on

1. Open **Settings → Local API** and press **Switch on**. The status line shows the address.
2. Under **New key**, give the key a name and choose its permissions: read catalog and state, install, update, remove, and update and restart the launcher (`launcher_update`).
3. Press **Create key** and copy the key. It is shown once; afterwards it lives only in the system keyring (macOS Keychain, Windows Credential Manager, the Secret Service on Linux), under the service `ShiftAnything local API`.
4. **Revoke** removes a key at once. Requests with it are refused from the next one.

Send keys only while Sh*ftAnything is running and Settings shows **On at http://127.0.0.1:47615**: whatever listens on the port receives the key. If Settings says the port is busy, another program holds it; do not send the key until it is gone.

## Use it

Keep the key in an environment variable rather than in the command line, so it stays out of shell history.

```sh
read -rs SHIFTANYTHING_KEY   # paste the key, then Enter
curl -s -H "Authorization: Bearer $SHIFTANYTHING_KEY" "http://127.0.0.1:47615/v1/catalog?q=handy"
curl -s -H "Authorization: Bearer $SHIFTANYTHING_KEY" http://127.0.0.1:47615/v1/inventory
curl -s -H "Authorization: Bearer $SHIFTANYTHING_KEY" -H "Content-Type: application/json" \
  -d '{"operation":"install","apps":["handy"]}' http://127.0.0.1:47615/v1/requests
curl -s -H "Authorization: Bearer $SHIFTANYTHING_KEY" http://127.0.0.1:47615/v1/requests/<request_id>
```

Use `127.0.0.1`, not `localhost`: some clients resolve `localhost` to `::1`, where nothing listens.

| Request | Permission | Answer |
|---|---|---|
| `GET /v1/catalog?q=` | read | apps of the curated catalog, filtered by id, name or description |
| `GET /v1/apps/<id>` | read | one catalog entry |
| `GET /v1/inventory` | read | installed versions, jobs and outcomes; `stale: true` when older than 10 seconds; `launcher_update`, the launcher's own update, with `last_check` (`outcome` `up_to_date`, `available` or `failed`, and for `failed` a `reason`: `network`, `server`, `release` or `other`; `at` in Unix seconds), absent until a first check ends |
| `POST /v1/requests` | install, update (`update`, `update_all`), remove; `cancel` with any of the three | `202` and a `request_id` |
| `GET /v1/requests/<id>` | read | the request's state and per-app outcomes |
| `GET /v1/launcher-update` | read | the launcher's own update as it is right now (same fields as `launcher_update` in the inventory), for polling |
| `POST /v1/launcher-update/check` | launcher_update | starts the check for a newer launcher, the one the window's button runs; `202` when this request started it |
| `POST /v1/launcher-update/install` | launcher_update | downloads, verifies the publisher's signature and installs the update a check found, then restarts the launcher when its jobs are idle; `202` when this request started the download; the launcher then **restarts by itself** |

`open` is not available through the API. A queued request is **not** a completed one: Sh*ftAnything checks it again and asks for approval in its window, exactly as for requests from the MCP server (`docs/mcp.md`); both use the same bridge, so one waits while the other is queued (`approval_queue_busy`).

## The launcher's own update

The two `POST` steps run the very code the window's buttons run, so the publisher's signature is checked exactly as there; they take no body (a body is refused with 400), so an agent cannot name a version, an address or a file, and `install` only installs what the last `check` found. No approval in the window is asked: the key's permission is the approval, which is what lets a locked screen be updated. That permission is `launcher_update`, separate from `update` (the apps): a key made before it existed, with `update`, does not get it, and a key that has it can replace the launcher and restart it, so give it only to an agent you trust with that. **After a successful `install` the launcher restarts on its own** once its running jobs are idle, without asking again; the window closes and the same version of the app starts again as the new one.

`202` means this very request **started** the step, never that it finished: the answer repeats the state (`checking`, `downloading`) with `completed: false`. Poll `GET /v1/launcher-update` until `status` is `idle` (nothing newer; see `last_check`), `available` (a check found `available_version`), or `error` (`error` has the code); after `install` it goes `downloading`, `restart_pending`, `restarting`, and the launcher then starts again as the new version (the API is unreachable for a few seconds). When the step did not start the answer is `409`, never `202`: `launcher_update_failed` with the launcher's own code in `detail` (`update_unavailable` when no check found anything, `installation_unsupported` for a build that takes no signed updates, `check_failed`, `release_invalid`, `channel_invalid`) or `launcher_update_busy` with the current `status` in `detail`: a check or download already under way (or a restart waiting) is answered `409`, never `202`, because this request started nothing. `500 internal_error` means the launcher's updater could not be asked at all (a lock failed; `detail` has the reason): nothing was started. `503 launcher_update_unavailable` means the window has not handed over its updater yet. The MCP server does not have these steps; it still reads the state through `get_inventory`.

## Refusals

| Status | Why |
|---|---|
| 401 `invalid_key` | no key, a wrong key or a revoked one |
| 403 `permission_missing` | the key lacks the permission named in `detail` |
| 403 `browser_origin_refused` | the request carries `Origin` or `Sec-Fetch-Site` from a web page |
| 421 `host_not_allowed` | `Host` is not `127.0.0.1:47615` or `localhost:47615` (DNS rebinding) |
| 409 `invalid_native_state`, `approval_queue_busy` | the app cannot do that now, or another request waits for approval |
| 403 `permission_missing` with `launcher_update` | the key lacks the launcher-update permission |
| 409 `launcher_update_failed`, `launcher_update_busy` | the launcher's own update step did not start; `detail` says why |
| 500 `internal_error` | the launcher's updater could not be asked; nothing started |
| 503 `launcher_unavailable_or_stale` | the window is not publishing its state |

No response carries CORS headers.

## Records

Every request with a valid key is written to `local-api/audit.jsonl` in the app's data folder (key id, method, path without query, status, reason, request id); refusals without a valid key go to `refused.jsonl`. Keys are never written there, nor in `keys.json`, which lists only ids, names and permissions. Settings shows the last 10 actions.
