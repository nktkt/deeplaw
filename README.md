# deeplaw

A terminal UI for searching Japanese statutes via the **e-Gov Law API v2**
and explaining them with **DeepSeek** — written in Rust.

```
┌─ Search ──────┐┌─ Law text ─────────────────┐
│ /個人情報      ││ 個人情報の保護に関する法律     │
└──────────────┘│ 第一条 ...                    │
┌─ Results ─────┐│                              │
│ ▶ Personal Info││                              │
│   Telecom Act   │└──────────────────────────────┘
│   ...           │┌─ DeepSeek explanation ──────┐
│                 ││ ## Summary                   │
│                 ││ This act governs… (streamed)│
└──────────────┘├─ Question ──────────────────┤
│                 ││ ▏                            │
└──────────────┘└──────────────────────────────┘
 deeplaw  ⠹ Streaming...
```

## Features

- **Full-text search** of Japanese laws (constitution, acts, cabinet orders,
  ministerial ordinances) through the official **e-Gov Law API v2** — no API key required.
- **Suggest-as-you-type**: ~80 popular Japanese statutes are bundled as a
  static dictionary, augmented with persisted search history.
- **Article-level navigation** (`[` / `]`) and an fzf-style **article picker**
  (`a`) — instantly jump to any article in laws with hundreds or thousands of articles.
- **DeepSeek streaming explanations** with full Markdown rendering
  (headings, bullets, bold, code blocks, quotes, tables) inside the TUI.
- Choose to explain the **entire law** or just the **selected article**.
- **Multi-turn follow-up questions** in a persistent chat box — every conversation
  is auto-saved as JSON to `~/.config/deeplaw/history/`.
- **Conversation history browser** (`H`) with rename and delete.
- **Markdown export** (`Y`) and **clipboard copy** (`y`) for any conversation.
- **Revisions view** (`r`) showing the amendment history of the current law.
- **In-law incremental search** (`Ctrl-F`) with `n`/`N` navigation between matches.
- **7 UI / output languages**: Japanese, English, French, Chinese, Russian, Hebrew, Korean.
- **Runtime model switching** (`m`) between `deepseek-chat`, `deepseek-reasoner`,
  `deepseek-v4-flash`, `deepseek-v4-pro`. Selection is persisted.
- Hardware-cursor positioning so **Japanese IME composition** appears inside the
  input boxes — not at the bottom of the screen.

## Build

```bash
cargo build --release
```

To install globally to `~/.cargo/bin/`:

```bash
cargo install --path .
```

Requires Rust ≥ 1.75 and a terminal with truecolor support for the best look
(the brand color is `#2B4593`).

## Configuration

Get a DeepSeek API key from <https://platform.deepseek.com>. Then either:

**A. Project-local `.env`** (copy from `.env.example`):

```bash
cp .env.example .env
$EDITOR .env  # paste your sk-... key
```

**B. User-global `~/.config/deeplaw/.env`** (recommended when installed globally):

```bash
mkdir -p ~/.config/deeplaw
chmod 700 ~/.config/deeplaw
cat > ~/.config/deeplaw/.env <<'EOF'
DEEPSEEK_API_KEY=sk-your-key-here
DEEPSEEK_MODEL=deepseek-chat
EOF
chmod 600 ~/.config/deeplaw/.env
```

**C. Shell environment**:

```bash
export DEEPSEEK_API_KEY=sk-your-key-here
deeplaw
```

The model can also be picked at runtime with `m` and is persisted to
`~/.config/deeplaw/model.txt` for future sessions.

## Run

```bash
deeplaw
```

A startup banner and a language selection screen appear first. Pick one with
`↑/↓` and `Enter`.

## Keys

### Search pane (left)
| Key | Action |
|---|---|
| `/` | Focus the search box |
| `↓` `↑` | Move within suggestion popup |
| `Tab` | Insert highlighted suggestion into the query |
| `Enter` | Run the search (or open the highlighted result) |
| `Esc` | Cancel input |

### Law text pane (right top)
| Key | Action |
|---|---|
| `j` `k` (or `↓` `↑`) | Scroll 3 lines |
| `d` `u` (or `PgDn` `PgUp`) | Scroll 15 lines |
| `]` `[` | Next / previous article |
| `a` | Open the article picker (filterable list) |
| `c` | Clear the current article selection |
| `Ctrl-F` | Incremental search inside the body |
| `n` `N` | Next / previous match |
| `r` | Show the amendment history of this law |

### Explanation & question (right bottom)
| Key | Action |
|---|---|
| `e` | Ask DeepSeek to explain (whole law or selected article) |
| `Tab` | Cycle focus through Results → Law → Explanation → Question |
| `f` | Focus the question box (works even when IME captures `f`, use Tab) |
| `Enter` (in question box) | Submit the question |
| `Esc` (in question box) | Defocus the question box |

### Global
| Key | Action |
|---|---|
| `H` | Conversation history browser |
| `y` / `Y` | Copy conversation to clipboard / export to `~/Documents/deeplaw/` |
| `m` | DeepSeek model picker (persists choice) |
| `?` | This help, in-app |
| `q` / `Ctrl-C` | Quit |

In the **history browser**: `Enter` opens, `r` renames, `x` / `Del` deletes.

## Architecture

- `src/egov.rs` — e-Gov Law API v2 client (`/keyword`, `/law_data/{id}`,
  `/law_revisions/{id}`); article parser
- `src/deepseek.rs` — DeepSeek `/chat/completions` SSE streaming
- `src/suggest.rs` — Static dictionary of common Japanese law titles for autocomplete
- `src/history.rs` — `Conversation` schema + JSON persistence + search-history /
  model preference files
- `src/app.rs` — App state, screen / mode / focus state machine
- `src/event.rs` — `AppEvent` enum (channel between async tasks and the UI loop)
- `src/i18n.rs` — UI strings for 7 languages, plus the language → DeepSeek
  prompt mapping
- `src/ui.rs` — All `ratatui` rendering: panes, overlays, banner, markdown
  renderer, hanging-indent line wrapper
- `src/main.rs` — `tokio::select!` event loop, terminal setup, key dispatch

## Persistence layout

```
~/.config/deeplaw/
├── .env                      # your API key (chmod 600)
├── model.txt                 # last selected DeepSeek model
├── search_history.json       # past search queries
└── history/
    └── <id>.json             # one conversation per file
```

## Notes

- The e-Gov Law API is free and requires no key, but please avoid abusive
  request rates. A `User-Agent` header is set explicitly.
- DeepSeek streaming uses `reqwest::bytes_stream` plus a hand-rolled SSE
  parser that handles `[DONE]` sentinels and keep-alive frames.
- Law data is published under the **Government of Japan Standard Terms of
  Use v2.0**. Commercial use is permitted with attribution to e-Gov.
- This program is unaffiliated with the Digital Agency of Japan and
  unaffiliated with DeepSeek.

## License

MIT
