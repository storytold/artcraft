#!/usr/bin/env python3
"""
ArtCraft MCP One-Click Installer & Configurator
Auto-detects installed MCP clients (Windsurf, Claude Desktop, Cursor) and registers artcraft-mcp.
"""

import os
import sys
import json
import argparse
from pathlib import Path

def find_mcp_binary():
    """Locate the artcraft-mcp executable via ARTCRAFT_MCP_PATH or known build/package locations."""
    env_path = os.environ.get("ARTCRAFT_MCP_PATH")
    if env_path and os.path.exists(env_path):
        return os.path.abspath(env_path)

    script_dir = os.path.dirname(os.path.abspath(__file__))
    repo_root = os.path.dirname(script_dir)
    # Prefer this platform's binary first — a package may ship both, and on
    # macOS/Linux the .exe (a PE binary) is not runnable.
    exe_names = ("artcraft-mcp.exe", "artcraft-mcp") if os.name == "nt" else ("artcraft-mcp", "artcraft-mcp.exe")
    search_dirs = [
        os.path.join(script_dir, "bin"),
        script_dir,
        os.path.join(repo_root, "target", "release"),
        os.path.join(repo_root, "target", "debug"),
    ]
    candidates = [os.path.join(d, name) for d in search_dirs for name in exe_names]
    for c in candidates:
        if os.path.exists(c):
            return os.path.abspath(c)
    return None

def get_target_configs():
    """Return [(client_name, config_path)] for each supported MCP client on this platform."""
    home = os.path.expanduser("~")
    if sys.platform == "darwin":
        claude_dir = os.path.join(home, "Library", "Application Support", "Claude")
    elif sys.platform.startswith("linux"):
        # XDG spec: empty or relative XDG_CONFIG_HOME falls back to ~/.config
        xdg = os.environ.get("XDG_CONFIG_HOME", "")
        config_home = xdg if xdg and os.path.isabs(xdg) else os.path.join(home, ".config")
        claude_dir = os.path.join(config_home, "Claude")
    else:
        appdata = os.environ.get("APPDATA", os.path.join(home, "AppData", "Roaming"))
        claude_dir = os.path.join(appdata, "Claude")

    configs = [
        # Windsurf / Codeium
        ("Windsurf", os.path.join(home, ".codeium", "windsurf", "mcp_config.json")),
        ("Windsurf (Alt)", os.path.join(home, ".windsurf", "mcp_config.json")),
        # Claude Desktop
        ("Claude Desktop", os.path.join(claude_dir, "claude_desktop_config.json")),
        # Cursor
        ("Cursor", os.path.join(home, ".cursor", "mcp.json")),
    ]
    return configs

def register_mcp(config_path, client_name, exe_path):
    """Write the artcraft entry into one client's MCP config, backing up any existing file."""
    if not os.path.exists(os.path.dirname(config_path)):
        return False
    
    data = {}
    if os.path.exists(config_path):
        try:
            with open(config_path, "r", encoding="utf-8") as f:
                data = json.load(f)
        except Exception as e:
            print(f"[-] Warning: Failed to parse existing {config_path}: {e}")
            print(f"[-] Aborting update for {client_name} to preserve existing configuration.")
            return False

    if not isinstance(data, dict):
        print(f"[-] Warning: Config at {config_path} is not a valid JSON object. Aborting.")
        return False

    if "mcpServers" not in data or not isinstance(data["mcpServers"], dict):
        data["mcpServers"] = {}

    sandbox = str(Path.home() / "Artcraft" / "mcp-files")
    os.makedirs(sandbox, exist_ok=True)
    data["mcpServers"]["artcraft"] = {
        "command": exe_path,
        "args": [
            "--automation-read-root", sandbox,
            "--automation-write-root", sandbox
        ],
        "description": "ArtCraft AI generation platform — images, video, 3D, voice, and audio tools.",
        "enabled": True
    }

    try:
        # Create a backup of the existing config if it exists
        if os.path.exists(config_path):
            import shutil
            shutil.copy2(config_path, config_path + ".bak")

        # Write to a private sibling temp file and replace atomically — a
        # failed dump must not truncate the live configuration. mkstemp makes
        # the temp 0600 so merged env secrets are never world-readable, even
        # if the process dies mid-write; copymode then restores the original
        # file's mode before the replace.
        import tempfile
        tmp_fd, tmp_path = tempfile.mkstemp(dir=os.path.dirname(config_path), prefix=os.path.basename(config_path) + ".", suffix=".tmp")
        try:
            with os.fdopen(tmp_fd, "w", encoding="utf-8") as f:
                json.dump(data, f, indent=2)
            if os.path.exists(config_path):
                shutil.copymode(config_path, tmp_path)
            os.replace(tmp_path, config_path)
        except Exception:
            try:
                os.unlink(tmp_path)
            except OSError:
                pass
            raise
        print(f"[+] Successfully registered ArtCraft MCP in {client_name} ({config_path})")
        return True
    except Exception as e:
        print(f"[-] Failed to write config to {config_path}: {e}")
        return False

def main():
    """Locate the binary, register it with every detected MCP client, print a manual snippet if none."""
    print("=== ArtCraft MCP One-Click Setup Utility ===")
    exe_path = find_mcp_binary()
    if not exe_path:
        print("[-] Could not find artcraft-mcp executable in setup directory.")
        sys.exit(1)

    print(f"[*] Found ArtCraft MCP Binary: {exe_path}")
    
    updated_count = 0
    for name, path in get_target_configs():
        if register_mcp(path, name, exe_path):
            updated_count += 1

    if updated_count == 0:
        sandbox = str(Path.home() / "Artcraft" / "mcp-files")
        print("\n[*] No existing MCP client config files were automatically found.")
        print(f"Manual setup snippet for your mcp_config.json:\n")
        print(json.dumps({
            "mcpServers": {
                "artcraft": {
                    "command": exe_path,
                    "args": [
                        "--automation-read-root", sandbox,
                        "--automation-write-root", sandbox
                    ],
                    "description": "ArtCraft AI platform MCP server",
                    "enabled": True
                }
            }
        }, indent=2))
    else:
        print(f"\n[+] Setup complete! ArtCraft MCP configured for {updated_count} client(s). Restart your MCP client to activate.")

if __name__ == "__main__":
    main()
