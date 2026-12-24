"""Talks to `oma-code mcp` with the official client library for Python, version 1 or 2."""

import asyncio
import sys
from importlib.metadata import version

from mcp import StdioServerParameters

PROGRAM, PROJECT = sys.argv[1:]
SERVER = StdioServerParameters(command=PROGRAM, args=["mcp", "--project", PROJECT])


async def look(client, protocol):
    assert len((await client.list_tools()).tools) == 8
    found = await client.call_tool("code_search", {"pattern": "oma-code mcp", "literal": True})
    assert "matching line" in found.content[0].text, found
    wrong = await client.call_tool("code_search", {"patern": "a"})
    assert "unknown field `patern`" in wrong.content[0].text, wrong
    print(f"Python {version('mcp')}, {protocol}: fine")


async def one():
    from mcp import ClientSession
    from mcp.client.stdio import stdio_client

    async with stdio_client(SERVER) as (read, write), ClientSession(read, write) as client:
        await look(client, (await client.initialize()).protocolVersion)


async def two():
    from mcp import Client

    for mode in ["auto", "legacy", "2026-07-28"]:
        async with Client(SERVER, mode=mode) as client:
            await look(client, client.protocol_version)


asyncio.run(one() if version("mcp").startswith("1.") else two())
