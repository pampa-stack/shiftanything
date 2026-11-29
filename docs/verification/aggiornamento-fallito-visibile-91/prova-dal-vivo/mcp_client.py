import asyncio, json, shutil, sys
from pathlib import Path
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

bridge = Path(sys.argv[1]).resolve()
repo = Path(sys.argv[2]).resolve()
support = bridge / "mcp"
support.mkdir(exist_ok=True)
for source in ["tools/mcp_catalogo.py", "tools/shifter.py", "tools/etichette_agente.py", "crates/core/curated.json", "crates/core/shifter.json", "crates/core/classifica.json"]:
    shutil.copyfile(repo / source, support / Path(source).name)

async def main():
    params = StdioServerParameters(command=sys.executable, args=[str(support / "mcp_catalogo.py"), "--automation-read-root", str(bridge), "--automation-write-root", str(bridge), "--bridge-root", str(bridge)])
    async with stdio_client(params) as (reader, writer):
        async with ClientSession(reader, writer) as session:
            await session.initialize()
            state = (await session.call_tool("get_inventory", {})).structuredContent
            print(json.dumps({"stale": state.get("stale"), "launcher_update": state.get("launcher_update"), "error": state.get("error")}, indent=1))
asyncio.run(main())
