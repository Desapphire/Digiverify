#!/usr/bin/env bash

# Resolve project root
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BACKEND_DIR="$DIR/backend"
FRONTEND_DIR="$DIR/frontend"

# Helper to find a terminal launcher
launch_terminal() {
  local TITLE="$1"
  local CMD="$2"

  if command -v kgx >/dev/null 2>&1; then
    kgx -T "$TITLE" -e bash -c "$CMD" &
  elif command -v gnome-terminal >/dev/null 2>&1; then
    gnome-terminal --title="$TITLE" -- bash -c "$CMD" &
  elif command -v xterm >/dev/null 2>&1; then
    xterm -title "$TITLE" -e bash -c "$CMD" &
  else
    echo "No supported graphical terminal emulator found (kgx, gnome-terminal, xterm)."
    return 1
  fi
}

echo "Launching Digiverify in 3 separate console windows..."

# 1. Backend Terminal
launch_terminal "Digiverify - Backend (Port 5000)" \
  "echo -e '\033[0;36m=== DIGIVERIFY BACKEND ===\033[0m'; cd '$BACKEND_DIR' && npm run dev; exec bash"

# Small delay before launching the next window
sleep 1

# 2. Frontend Terminal
launch_terminal "Digiverify - Frontend (Port 5173)" \
  "echo -e '\033[0;32m=== DIGIVERIFY FRONTEND ===\033[0m'; cd '$FRONTEND_DIR' && npm run dev -- --host; exec bash"

# Small delay before launching the next window
sleep 1

# 3. Cloudflare Tunnel Terminal
launch_terminal "Digiverify - Cloudflare Tunnel" \
  "echo -e '\033[1;33m=== CLOUDFLARE TUNNEL (digiverify) ===\033[0m'; echo -e 'Public URL: \033[1;32mhttps://digiverify.freeacc.eu.org\033[0m\n'; cloudflared tunnel run digiverify; exec bash"

echo "All 3 terminals launched successfully!"
