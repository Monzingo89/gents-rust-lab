#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
# This optional profile never changes the default company configuration.
export CONFIG=config/company.qwen4.local.json GENTS_LOCAL_SMALL_LANES=0
export GENTS_EMAIL_AUTO_START=0 GENTS_DISABLE_SCHEDULER=1 GENTS_AUTO_RESUME=0 GENTS_OFFICE_ACTIVITY=0
export GENTS_RUNTIME_PROBE_TIMEOUT_MS=180000
export LLAMA_SERVER="${LLAMA_SERVER:-$PWD/data/runtimes/llama-b13171/llama-b13171/llama-server}"
if [ ! -x "$LLAMA_SERVER" ]; then
  echo "Install the documented llama.cpp b13171 runtime or set LLAMA_SERVER; no automatic download." >&2
  exit 1
fi
export CORS_ORIGINS=http://127.0.0.1:1420,http://localhost:1420,tauri://localhost,http://tauri.localhost
# Ollama is separate from the application's owned RuntimePool. Release its
# resident models through its own lifecycle API before admitting this profile.
python3 - <<'PY'
import json, urllib.request, urllib.error
try:
    with urllib.request.urlopen('http://127.0.0.1:11434/api/ps', timeout=3) as response:
        loaded = json.load(response).get('models', [])
except urllib.error.URLError:
    loaded = []
for model in loaded:
    body = json.dumps({'model':model['name'], 'keep_alive':0}).encode()
    request = urllib.request.Request('http://127.0.0.1:11434/api/generate',data=body,headers={'Content-Type':'application/json'})
    with urllib.request.urlopen(request,timeout=30) as response:
        response.read()
if loaded:
    with urllib.request.urlopen('http://127.0.0.1:11434/api/ps', timeout=3) as response:
        if json.load(response).get('models'): raise SystemExit('Ollama still has resident models; Qwen4 not started')
print('Qwen4 CEO: local llama.cpp, 4096 context, one slot, SSD-backed Engram. Background jobs disabled.')
PY
exec sh scripts/run-company.sh
