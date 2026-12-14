#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
# ABOUTME: Generates the tools documentation from registry.toml.
# ABOUTME: Enriches output with metadata from mise's registry (descriptions, etc).
"""
Generates the tools documentation from registry.toml.

Usage: uv run scripts/generate-tools-docs.py > docs/reference/supported-tools.md
"""

import json
import subprocess
import tomllib
from pathlib import Path

TRASH_CLI_URL = "https://github.com/andreafrancia/trash-cli"

# (GitHub URL, description) for tools mise's registry describes wrongly or not
# at all: its bare `cf` is Cloud Foundry, and it has no trash-cli entry.
METADATA_OVERRIDES: dict[str, tuple[str, str]] = {
    "cf": ("https://github.com/cloudflare/cf", "Cloudflare's command line client"),
    "trash": (TRASH_CLI_URL, "Put files in trash"),
    "trash-empty": (TRASH_CLI_URL, "Empty trash"),
    "trash-list": (TRASH_CLI_URL, "List trashed files"),
    "trash-put": (TRASH_CLI_URL, "Put files in trash"),
    "trash-restore": (TRASH_CLI_URL, "Restore trashed file"),
}


def get_mise_registry() -> dict[str, dict]:
    """Fetch tool metadata from mise's registry."""
    try:
        result = subprocess.run(
            ["mise", "registry", "--json"],
            capture_output=True,
            text=True,
        )
        if result.returncode != 0:
            return {}

        data = json.loads(result.stdout)
        # Convert list to dict keyed by short name
        return {item["short"]: item for item in data}
    except (FileNotFoundError, json.JSONDecodeError, KeyError):
        # mise not installed or invalid output
        return {}


def get_github_url(backends: list[str]) -> str | None:
    """Extract GitHub URL from backend info if possible."""
    for backend in backends:
        if backend.startswith("aqua:"):
            # aqua format: aqua:owner/repo or aqua:owner/repo/cmd
            parts = backend.replace("aqua:", "").split("/")
            if len(parts) >= 2:
                return f"https://github.com/{parts[0]}/{parts[1]}"
    return None


def main():
    registry_path = Path(__file__).parent.parent / "registry.toml"
    with open(registry_path, "rb") as f:
        registry = tomllib.load(f)

    patterns = registry.get("patterns", {})
    tools = registry.get("tools", {})
    mise_registry = get_mise_registry()

    print("---")
    print("title: Supported tools")
    print(
        "description: The tools that misecompsync writes completions for, "
        "and the shells each one supports."
    )
    print("sidebar:")
    print("  order: 4")
    print("---")
    print()
    print("These tools have an entry in the built-in registry. Sync writes a file for a tool")
    print("when mise has it installed. To add a tool that is not here, see")
    print("[Registry format](/docs/reference/registry-format/) and [Add your own tools](/docs/guides/add-your-own-tools/).")
    print()
    print("| Tool | Description | Zsh | Bash | Fish |")
    print("|------|-------------|-----|------|------|")

    for tool in sorted(tools.keys()):
        config = tools[tool]

        if isinstance(config, str):
            # Pattern reference - look up the pattern
            pattern = patterns.get(config, {})
            zsh = "✓" if pattern.get("zsh") else ""
            bash = "✓" if pattern.get("bash") else ""
            fish = "✓" if pattern.get("fish") else ""
        else:
            # Explicit commands dict
            zsh = "✓" if config.get("zsh") else ""
            bash = "✓" if config.get("bash") else ""
            fish = "✓" if config.get("fish") else ""

        if tool in METADATA_OVERRIDES:
            github_url, description = METADATA_OVERRIDES[tool]
        else:
            meta = mise_registry.get(tool, {})
            description = meta.get("description", "")
            github_url = get_github_url(meta.get("backends", []))

        # Truncate long descriptions
        if len(description) > 50:
            description = description[:47] + "..."

        # Try to create a linked tool name
        if github_url:
            tool_display = f"[{tool}]({github_url})"
        else:
            tool_display = tool

        print(f"| {tool_display} | {description} | {zsh} | {bash} | {fish} |")

    print()
    print(f"**Total: {len(tools)} tools**")
    print()
    print("A tick means the tool prints a completion script for that shell. An empty cell means it does not.")


if __name__ == "__main__":
    main()
