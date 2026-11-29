# /// script
# requires-python = ">=3.11"
# dependencies = ["mcp==1.30.0"]
# ///
"""Exercise the real stdio transport, with repository-scoped roots and no user data."""
import asyncio
import sys
import json
import tempfile
import time
from pathlib import Path
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

async def main():
    root = Path(__file__).resolve().parents[1]
    expected_total = len(json.loads((root / "crates/core/curated.json").read_text()))
    params = StdioServerParameters(command=sys.executable, args=[str(root / "tools/mcp_catalogo.py"), "--automation-read-root", str(root), "--automation-write-root", str(root)])
    async with stdio_client(params) as (reader, writer):
        async with ClientSession(reader, writer) as session:
            await session.initialize()
            tools = (await session.list_tools()).tools
            assert {tool.name for tool in tools} == {"catalog_filters", "search_apps", "get_app", "comparison_profiles", "compare_apps", "kit_rankings"}
            assert all(tool.annotations.readOnlyHint for tool in tools)
            filters = (await session.call_tool("catalog_filters", {})).structuredContent
            assert filters["total"] == expected_total
            results = (await session.call_tool("search_apps", {"query": "Handy", "publisher": "CJ Pais", "level": "base"})).structuredContent
            assert any(app["id"] == "handy" for app in results["apps"])
            for app_id in ["prompticraft", "eyecraft", "oneshotanything", "restic", "wine", "chatbox", "unknown-app"]:
                result = (await session.call_tool("get_app", {"app_id": app_id})).structuredContent
                assert result["error"] == "unknown_app"
            backrest = (await session.call_tool("get_app", {"app_id": "backrest"})).structuredContent["app"]
            assert backrest["name"] == "Backrest" and backrest["repo"].endswith("garethgeorge/backrest")
            for query in ["Granola", "Linear", "OCR"]:
                results = (await session.call_tool("search_apps", {"query": query})).structuredContent
                assert results["total"] > 0, query
            flathub = (await session.call_tool("search_apps", {"query": "LibreOffice"})).structuredContent
            office = next(app for app in flathub["apps"] if app["id"] == "libreoffice")
            assert office["popularity"]["kind"] == "flathub_installs" and office["popularity"]["page"].startswith("https://flathub.org/apps/")
            meetily = (await session.call_tool("get_app", {"app_id": "meetily"})).structuredContent["app"]
            assert isinstance(meetily["agent"], list)
            photocraft = (await session.call_tool("get_app", {"app_id": "photocraft"})).structuredContent["app"]
            assert any(entry["kind"] == "mcp" and entry["source"].startswith("https://") and entry["verified_at"] for entry in photocraft["agent"])
            counts = filters["agent_control"]
            for control in ["mcp", "cli", "api", "none", "unchecked", "unknown"]:
                found = (await session.call_tool("search_apps", {"control": control, "limit": 30})).structuredContent
                assert found["total"] == counts["unchecked" if control == "unknown" else control], control
                for app in found["apps"]:
                    entries = app["agent"]
                    assert all(entry["source"].startswith("https://") and entry["verified_at"] for entry in entries), app["id"]
                    assert (not entries) if control in ("unchecked", "unknown") else any(entry["kind"] == control for entry in entries), (control, app["id"])
            # The label rule: official MCP, community MCP from 5 stars with its licence, below 5 stars no label.
            everything = [app for page_start in range(0, expected_total, 30) for app in (await session.call_tool("search_apps", {"limit": 30, "offset": page_start})).structuredContent["apps"]]
            assert len(everything) == expected_total
            assert not [app["id"] for app in everything if not app["agent"]], "an app without a control check"
            community_labels = hidden = official = 0
            for app in everything:
                label, mcps = app["agent_label"], [entry for entry in app["agent"] if entry["kind"] == "mcp"]
                if label and label["kind"] == "community_mcp":
                    community_labels += 1
                    assert label["stars"] >= 5, app["id"]
                    # The licence is always on the label; GitHub's NOASSERTION or no licence reads "not stated".
                    assert label["text"]["it"].endswith(label["license"] or "licenza non indicata"), app["id"]
                    assert label["text"]["en"].endswith(label["license"] or "License not stated"), app["id"]
                    assert any(not entry["official"] and entry["stars"] == label["stars"] and (entry.get("license") == label["license"] if label["license"] else (entry.get("license") or "").upper() in ("", "NOASSERTION")) for entry in mcps), app["id"]
                if label and label["kind"] == "mcp":
                    official += 1
                    assert any(entry["official"] for entry in mcps), app["id"]
                for entry in mcps:
                    if not entry["official"] and (entry.get("stars") or 0) < 5:
                        hidden += 1
                        assert not label or label["source"] != entry["source"], ("a community MCP under 5 stars gave a label", app["id"])
            assert community_labels and hidden and official, (community_labels, hidden, official)
            labelled_mcp = sum(1 for app in everything if app["agent_label"] and app["agent_label"]["kind"] in ("mcp", "community_mcp"))
            assert counts["mcp"] == labelled_mcp, (counts["mcp"], labelled_mcp)
            record = (await session.call_tool("get_app", {"app_id": "photocraft"})).structuredContent["app"]
            assert record["agent_label"]["kind"] == "mcp"
            tenacity = (await session.call_tool("get_app", {"app_id": "tenacity"})).structuredContent["app"]
            assert tenacity["platform_support"]["windows"] and tenacity["distribution"][0]["download_size"] > 0
            profiles = (await session.call_tool("comparison_profiles", {"query": "PHÓTOSHÓP®"})).structuredContent
            assert [profile["id"] for profile in profiles["profiles"]] == ["photoshop"]
            all_profiles = (await session.call_tool("comparison_profiles", {})).structuredContent["profiles"]
            seed = json.loads((root / "crates/core/shifter.json").read_text())
            assert {p["id"] for p in all_profiles} == {p["id"] for p in seed["profiles"]}
            async def comparison(**args):
                return (await session.call_tool("compare_apps", args)).structuredContent
            result = await comparison(profile_id="photoshop", selected_features=["layers", "reversible", "psd", "genfill"], required_features=["genfill"])
            photo = next(row for row in result["results"] if row["app_id"] == "photocraft")
            assert photo["coverage"] == 75 and photo["missing_required"] == ["genfill"]
            assert all(evidence.get("source") for evidence in photo["evidence"].values())
            result = await comparison(profile_id="photoshop", selected_features=["layers", "reversible", "psd"])
            assert next(row for row in result["results"] if row["app_id"] == "photocraft")["coverage"] == 100
            result = await comparison(profile_id="photoshop")
            assert not result["results"]
            result = await comparison(profile_id="photoshop", selected_features=["genfill"])
            assert not result["results"]
            assert (await comparison(profile_id="missing"))["error"] == "unknown_profile"
            assert (await comparison(profile_id="photoshop", selected_features=["missing"]))["error"] == "invalid_selection"
            assert (await comparison(profile_id="photoshop", required_features=["layers"]))["error"] == "invalid_selection"
            manual = await comparison(software_name="Photoshop", app_ids=["photocraft"], selected_features=["custom feature"])
            assert manual["manual"] and manual["results"][0]["coverage"] is None
            manual = await comparison(software_name="Photoshop", app_ids=["photocraft", "handy"], selected_features=["photoshop:genfill"])
            assert {row["app_id"]: row["coverage"] for row in manual["results"]} == {"photocraft": 0, "handy": None}
            manual = await comparison(software_name="Photoshop", selected_features=["custom feature"])
            assert manual["manual"] and not manual["results"]
            manual = await comparison(software_name="An unknown product", app_ids=["photocraft"], selected_features=["photoshop:layers", "custom:fixture"])
            # `custom:fixture` has no proof for any app: it is "to verify" (unverified 1) and stays out of the denominator.
            assert manual["results"][0]["coverage"] == 100 and manual["results"][0]["unverified"] == 1 and manual["results"][0]["evidence"]["photoshop:layers"]["source"]
            manual = await comparison(software_name="An unknown product", selected_features=["photoshop:layers", "custom:fixture"])
            assert any(row["app_id"] == "photocraft" and row["coverage"] == 100 and row["unverified"] == 1 for row in manual["results"])
            assert all((row["coverage"] or 0) > 0 for row in manual["results"])

            # A catalog-wide comparison returns only alternatives with positive coverage, so a profile with no `supported`
            # evidence answers with an empty list. Since #85 every profile has at least one `supported` proof, so that case
            # is no longer in the real data (it stays covered by the rule below: results exist exactly for the proven profiles).
            shifter_data = json.loads((root / "crates/core/shifter.json").read_text())
            proven = {p["id"] for p in shifter_data["profiles"] if any(e["state"] == "supported" for c in p["candidates"] for e in c["evidence"].values())}
            assert proven and len(proven) <= len(shifter_data["profiles"])
            for profile in all_profiles:
                selected = [feature["id"] for feature in profile["features"]]
                result = await comparison(profile_id=profile["id"], selected_features=selected, required_features=selected)
                assert bool(result["results"]) == (profile["id"] in proven), profile["id"]
                assert all((row["coverage"] or 0) > 0 for row in result["results"]), profile["id"]
                assert all(sum(row[k] for k in ["supported", "partial", "unsupported", "unverified"]) == len(selected) for row in result["results"])
            # The Kits ranking: the tool serves the file the core generated, and the launcher's window is tested against that same file.
            served = json.loads((root / "crates/core/classifica.json").read_text())
            first = (await session.call_tool("kit_rankings", {})).structuredContent
            assert first["ranking"] == served["rankings"][0] and first["ranking"]["id"] == "confirmed" and first["ranking"]["kind"] == "computed"
            assert first["shifter_checked_on"] == served["shifter_checked_on"] and first["kits_checked_on"] == served["kits_checked_on"]
            assert [item["id"] for item in first["available"]] == [item["id"] for item in served["rankings"]]
            counts = [row["value"] for row in first["ranking"]["rows"]]
            assert counts == sorted(counts, reverse=True) and counts[0] > 0 and len(counts) == len(all_profiles)
            assert [row["position"] for row in first["ranking"]["rows"]] == list(range(1, len(counts) + 1))
            assert all(row["compare_profile"] in {p["id"] for p in all_profiles} for row in first["ranking"]["rows"])
            for item in served["rankings"][1:]:
                survey = (await session.call_tool("kit_rankings", {"ranking": item["id"]})).structuredContent["ranking"]
                assert survey == item and survey["kind"] == "published" and survey["source"].startswith("https://") and survey["publisher"], item["id"]
            unknown = (await session.call_tool("kit_rankings", {"ranking": "nope"})).structuredContent
            assert unknown["error"] == "unknown_ranking" and len(unknown["available"]) == len(served["rankings"])
            top = first["ranking"]["rows"][0]
            assert await comparison(profile_id=top["compare_profile"]) is not None
            for row in first["ranking"]["rows"][:5]:
                for app_id in row["apps"]:
                    assert "app" in (await session.call_tool("get_app", {"app_id": app_id})).structuredContent, app_id
            print(f"PASS kit_rankings stdio: {len(served['rankings'])} rankings, {len(counts)} confirmed rows, identical to classifica.json")
            print(f"PASS sh*fter stdio: {len(all_profiles)} profiles; explicit/manual selection and evidence reuse")
            print(f"PASS stdio MCP: {filters['total']} apps, combined filters, unknown/deferred IDs rejected, exactly 6 read-only tools")

    await bridge_checks(root, params)
    await packaged_checks(expected_total)


async def bridge_checks(root, params):
    with tempfile.TemporaryDirectory(prefix=".mcp-proof-", dir=root) as folder:
        bridge = Path(folder)
        app = dict(id="handy", detected=True, installed=False, compatible=True, installable=True, update_available=False, job=None)
        state = dict(updated_at=int(time.time()), apps=[app], results={})
        def publish():
            state["updated_at"] = int(time.time())
            (bridge / "snapshot.json").write_text(json.dumps(state))
        publish()
        params = params.model_copy(update={"args": [*params.args, "--bridge-root", folder]})
        async with stdio_client(params) as (reader, writer):
            async with ClientSession(reader, writer) as session:
                await session.initialize()
                async def call(name, **args):
                    # The server calls a snapshot older than 10 s stale. The real launcher republishes it all the time; a fixture
                    # stamping it once failed whenever an earlier call stalled (an fsync on a busy disk took 18 s: #94). So the
                    # snapshot is republished before every call, and a call the server refused as stale (a stall between the
                    # stamp and the server's read) is made again, at most 3 times. The server checks staleness before it does
                    # anything, so repeating is safe; no other answer is repeated, and no assertion below expects "stale".
                    for _ in range(3):
                        publish()
                        result = await session.call_tool(name, args)
                        assert not result.isError, result
                        if (result.structuredContent or {}).get("error") != "launcher_unavailable_or_stale":
                            break
                    assert (result.structuredContent or {}).get("error") != "launcher_unavailable_or_stale", "snapshot still stale after 3 tries"
                    return result.structuredContent
                for op in ["update", "update_all", "open", "remove", "cancel"]:
                    assert (await call("request_action", operation=op, app_ids=["handy"]))["error"] == "invalid_native_state"
                    assert not (bridge / "request.json").exists()
                assert (await call("request_action", operation="install", app_ids=["unknown"]))["error"] == "unknown_native_recipe"
                assert (await call("get_request_status", request_id="unknown-task"))["error"] == "unknown_request"
                app["compatible"] = False
                publish()
                assert (await call("request_action", operation="install", app_ids=["handy"]))["error"] == "invalid_native_state"
                app["compatible"] = True
                app["installed"] = True
                app["can_remove"] = False
                app["can_open"] = False
                publish()
                assert (await call("request_action", operation="install", app_ids=["handy"]))["error"] == "invalid_native_state"
                for op in ["open", "remove"]:
                    assert (await call("request_action", operation=op, app_ids=["handy"]))["error"] == "invalid_native_state"
                    assert not (bridge / "request.json").exists()
                del app["can_open"]
                del app["can_remove"]
                app["update_available"] = True
                publish()
                queued = await call("request_action", operation="update_all", app_ids=["handy"])
                request = json.loads((bridge / "request.json").read_text())
                assert request["operation"] == "update_all" and request["id"] == queued["request_id"]
                assert not queued["completed"]
                assert (await call("request_action", operation="update", app_ids=["handy"]))["error"] == "approval_queue_busy"
                (bridge / "request.json").unlink()
                state["results"][request["id"]] = "rejected"
                publish()
                assert (await call("get_request_status", request_id=request["id"]))["state"] == "rejected"
                app["job"] = "Downloading"
                publish()
                cancel = await call("request_action", operation="cancel", app_ids=["handy"])
                assert "request_id" in cancel
                (bridge / "request.json").unlink()
                # These are explicit IPC fixtures, not claims of native execution.
                state["results"][cancel["request_id"]] = "approved; native operation requested (not completed)"
                state["results"][cancel["request_id"] + ":handy"] = "error: cancelled"
                publish()
                outcome = await call("get_request_status", request_id=cancel["request_id"])
                assert outcome["outcomes"][cancel["request_id"] + ":handy"] == "error: cancelled"
                app["job"] = None
                publish()
                (bridge / "request.json").symlink_to(bridge / "snapshot.json")
                assert (await call("request_action", operation="open", app_ids=["handy"]))["error"] == "approval_queue_busy"
                (bridge / "request.json").unlink()
                assert not list(bridge.glob(".request-*"))
                for _ in range(20):
                    queued = await call("request_action", operation="open", app_ids=["handy"])
                    assert json.loads((bridge / "request.json").read_text())["id"] == queued["request_id"]
                    (bridge / "request.json").unlink()
                print("PASS stdio action bridge with explicit temporary IPC fixtures: state rejection, bounded queue, cancellation, unknown IDs/tasks, outcomes, symlink rejection and complete publications")


async def packaged_checks(expected_total):
    if len(sys.argv) > 1:
        config = json.loads(Path(sys.argv[1]).read_text())["mcpServers"]["shiftanything"]
        packaged = StdioServerParameters(command=config["command"], args=config["args"])
        async with stdio_client(packaged) as (reader, writer):
            async with ClientSession(reader, writer) as session:
                await session.initialize()
                result = (await session.call_tool("catalog_filters", {})).structuredContent
                assert result["total"] == expected_total
                inventory = (await session.call_tool("get_inventory", {})).structuredContent
                assert inventory["error"] == "launcher_unavailable"
                bridge = Path(config["args"][-1])
                assert abs(time.time() - json.loads((bridge / "client.json").read_text())["last_seen"]) < 60
                print(f"PASS actual native-packaged server/config: scoped startup, {expected_total} apps, real tool heartbeat and honest missing launcher")

if __name__ == "__main__":
    asyncio.run(main())
