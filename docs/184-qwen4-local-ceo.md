# Optional Qwen4 local CEO

The existing default is still `config/company.local.json`. The optional `config/company.qwen4.local.json` selects `unsloth/Qwen4-35B-A3B-GGUF`, `UD-Q4_K_XL`, for CEO answers and staffing proposals. Existing worker models, company records, building, execution grants and independent acceptance remain in place.

## Start

From the repository root, keep these terminals running:

```sh
# Terminal 1: backend, sealed native MCP and owned model lifecycle
npm run company:qwen4
```

```sh
# Terminal 2: frontend with loopback API proxy
npm run dev
```

Open `http://127.0.0.1:1420/?autoconnect=1`. The backend also serves the UI at `http://127.0.0.1:8788/?autoconnect=1`. The main desk contains one CEO prompt and attachments. Planning options, saved conversations, connection settings and operations are collapsed. Simple answers are generated drafts; file/image work and larger tasks produce proposals for the existing reviewed execution flow.

`npm run company` retains the original launcher/default. No `.env` files or credentials were changed. The optional launcher disables background inference, scheduler, email auto-start and old-run auto-resume. It releases any Ollama-resident models through Ollama's lifecycle API before starting. Within the application, the existing exclusive `RuntimePool` evicts small lanes and the owned backend stops its previous model before loading another. External model services remain outside that pool.

## Runtime and files

The existing GGUF provider is **owned llama.cpp**, not Ollama. MLX is a separate adapter. The normal paths are:

* CEO HTTP planning API → existing scoped planning/audit → `RuntimePool` → `LocalRuntime` → authenticated loopback llama.cpp.
* Native MCP `execute_task` → durable scoped queue → shared task workflows/admission → the same runtime pool. Agent tools use the repository's schema-bound JSON protocols; native OpenAI `tool_calls` are a different contract.

The installed Homebrew runtime was `0.7.0`, build `11669`, commit `620d2225c`. It contained `qwen4exp` and lazy-loading flags, but a real load rejected the files with `unknown pre-tokenizer type: 'qwen4'`. Architecture names and flags alone did not prove compatibility.

The optional launcher instead uses the official Apple arm64 **llama.cpp 1.1.1-dev, build 13171, commit 88405c1af**, installed under ignored `data/runtimes/llama-b13171/llama-b13171/`. The official archive SHA-256 was verified as `2aabc6be47f7287c30c734c6af2118a765b8e1db17bde84af3a34c134561d84b`. The system installation was preserved. Set `LLAMA_SERVER` to an explicitly selected compatible executable to override this location. The launcher never downloads a runtime or model automatically.

Both original model files were reused in `models/qwen4-35b-a3b/`. Their sizes and hashes match the upstream Hugging Face LFS metadata:

| Original filename | Bytes | SHA-256 |
| --- | ---: | --- |
| `Qwen4-35B-A3B-UD-Q4_K_XL-00001-of-00002.gguf` | 24,719,106,144 | `df7f699db92f4950ec820c89925eb40d912ea6a4c3f0388610b37ffe8a9421e6` |
| `Qwen4-35B-A3B-UD-Q4_K_XL-00002-of-00002.gguf` | 11,520,258,240 | `419b93856e79a6f2338160d98d3b6b75042c57786af92c3010405b7b808dc4b4` |

Read-only GGUF inspection found `general.architecture=qwen4exp`, two shards, 912 tensors total, 911 in the first file and the Engram tensor in the second. `config/qwen4-35b-a3b.json` binds both exact files. The runtime profile verifies both shards; it does not merge, rename or modify them.

## Configuration and memory

The optional CEO profile freezes 4096 context tokens, reasoning off, up to 1024 final tokens, one candidate and one generation slot. It uses the existing fit policy with a 4096 MiB device margin and explicitly adds:

```text
--load-mode mmap --lazy-mode on --override-tensor per_layer_token_embd=CPU --jinja
```

The existing adapter supplies the first shard with `--model`; llama.cpp discovers the adjacent second shard. Its other arguments include `--host 127.0.0.1`, a private runtime port, `--ctx-size 4096`, `--parallel 1`, and the existing device-fit/context verification. The runtime API key is generated internally and is not printed here.

The host reports 38,654,705,664 bytes (36 GiB) unified memory. The two files total 36,239,364,384 bytes (36.24 GB / 33.75 GiB), leaving insufficient room for the OS and runtime if all weights are resident. The 11.52 GB Engram table must remain mmap-backed and lazily read from SSD. CPU placement alone would not establish SSD offloading; the explicit load/lazy flags matter. A live `vmmap` inspection found both original files mapped and the 10.7 GiB second shard mapped privately with 0 KiB resident at that snapshot. OS file cache can still grow and be reclaimed. This is not a hard process-memory cap, and ordinary RSS does not measure all Metal/unified allocation. Keep other large models unloaded and begin at 4096 tokens.

Qwen4 produces text. Image creation is delegated to the existing installed local FLUX `image_generate` tool; reference-image interpretation uses the existing pinned vision model. Current uploads retain the existing supported formats and limits: CSV/XLSX/JSON and PNG/JPEG/WebP, eight files and 8 MiB combined, with smaller JSON limits. A larger native graph or long attachment manifest may exceed 4096 tokens and must fail admission rather than silently expand context or truncate required inputs.

## Evidence

The private run evidence lives in `data/qwen4-integration/`.

* The full bounded `python3 scripts/local_evaluate.py` fixture baseline passed all 11 checks (report `data/local-evaluation/3816fcee-6c06-43c6-a0f1-70ce9b41c22e/report.json`). These use mock workers and real control-plane/transport checks.
* `cargo build --workspace --offline --locked` passed. The frontend production build passed. 45 focused Node checks plus six CEO boundary/runtime-fit Rust checks passed; these are control-plane checks, not model qualification.
* Real browser checks on the Vite frontend reported no JavaScript errors, one visible CEO prompt, a hidden legacy prompt, and the building visible. Desktop and mobile screenshots were captured; the mobile prompt appeared at y=346 px in a 390×844 viewport. The saved real answer `4` was reopened and displayed correctly in the actual UI. No mock responses were used for this layout check.
* A real owner HTTP request to the normal `/api/companies/{company}/planning/{session}` path asked “What is 2 + 2? Reply with only the number.” Qwen4 returned `4`, status `answered`, `answer_origin=local_ceo_generated`, and `verification_state=generated_unverified`.
* That first request took 175.26 seconds end to end, including integrity checks and cold loading. New conversations discard the previous backend/KV state under the existing session-isolation policy, so repeated new prompts can also incur verification/loading latency. Its receipt recorded 850 input tokens, 10 output tokens, finish `stop`, 4096 observed context, and $0 provider cost. The inference portion was about 1.6 seconds. This single tiny sample is not a throughput or general reasoning benchmark.
* The receipt's RSS sample was 529,632 KiB. A later `vmmap` snapshot showed about 33.9 GiB of mapped files and about 459.5 MiB physical footprint. Neither covers total Metal allocation or establishes a peak unified-memory bound. The loader also warned that a K/V Flash Attention operation used CPU placement for a Metal-assigned layer; the simple answer still completed. Do not interpret the small RSS as the model's total memory requirement.

The real native tool round trip passed in 93.86 seconds including loading. Qwen4 selected `integer_arithmetic` with the frozen input `[812,40]` minus `7`; the governed stdio MCP tool returned `845`, and Qwen4's second reply selected `finish` with summary `845`. Both calls observed a 4096-token context, and the native receipt identifies the actual tool call. The check used two real model calls and one real native tool call, not mock workers. Evidence: `data/qwen4-integration/9ac2c5f9-cb18-4903-8190-c97cec495855/report.json`. This verifies one repository JSON tool protocol case, not native OpenAI function calling or general MCP-agent competence. A further real CEO API request asked for a proposed 256×256 red-cube PNG task. In 176.89 seconds including verification/loading, Qwen4 returned a `ready` proposal with Engineer Gent using `image_generate` and a separate QA stage using `image_review`. The existing roster/tool/proposal checks accepted it. This was planning only: no PNG was created, no worker execution or image-quality acceptance was established. Image generation, PDF delivery, long attachments, large native graphs and general multi-agent completion remain unqualified by these checks.

Sources: [Unsloth local Qwen4 guide](https://unsloth.ai/docs/models/qwen4), [model files](https://huggingface.co/unsloth/Qwen4-35B-A3B-GGUF/tree/main/UD-Q4_K_XL), [official llama.cpp b13171 release](https://github.com/ggml-org/llama.cpp/releases/tag/b13171), [Qwen4 support change](https://github.com/ggml-org/llama.cpp/pull/33626).

The opt-in native tool check is reproducible with other model services stopped:

```sh
LLAMA_SERVER="$PWD/data/runtimes/llama-b13171/llama-b13171/llama-server" \
GENTS_MCP_TRANSPORT=stdio \
cargo test -p gents-harness --offline --locked \
  gguf_profile::live::qwen4_native_tool_round_trip -- \
  --ignored --exact --nocapture --test-threads=1
```

It freezes the arithmetic input and oracle before dispatch, allows two local model calls and one native tool call, creates a separate company with only arithmetic/finish grants, compares the native result and final model summary, and stops its owned runtime. Its 360-second bound and receipt checks are not broader worker qualification. Each invocation creates a new evidence directory; failures must be inspected before retrying. `provenance.json` binds the tested binary/config/source hashes and runtime archive; no source publication is claimed.
