# Cursor Byok Lite

**Run Cursor's agent on your own models. No relay in the middle, no ads, no phoning home to us.**

[Download](https://github.com/aursov/cursor-byok-lite/releases/latest) · [Where your data goes](#where-your-data-goes) · [Differences from the original](#differences-from-cursor-byok) · [Русский](./README-RU.md)

Cursor Byok Lite is a desktop app that puts a small gateway between Cursor and the model you choose. You keep working in Cursor as usual: the agent, its tools, MCP, and subagents stay. The model behind them can be Claude, GPT, DeepSeek, Kimi, GLM, or anything else with an OpenAI- or Anthropic-compatible API, paid with your own key or with a ChatGPT, Grok, or Google account you already have.

![Overview: token usage, cache hit rate, and estimated cost](./images/overview-en.png)

<sub>Screenshots show the built-in demo data.</sub>

## What you get

- **Your models next to Cursor's.** Both appear in the same model picker. Pick yours and the gateway answers; pick an official one and the request goes to Cursor untouched.
- **Accounts instead of API keys.** Built-in plugins sign in to ChatGPT, Grok, or Google and use the quota included with that account.
- **Code search by meaning.** The agent gets a local semantic index of your project. In the [bundled React and Vue benchmark](./support/benchmarks/semble/results/latest.md), 19 of 20 plain-English queries found the right code in the top five results.
- **Web search without a search key.** The gateway queries public search engines directly and merges the results.
- **A bill you can check.** Every call is logged with its status, latency, tokens, and cache use. Set your own token prices to see the estimated cost.
- **One endpoint for other tools.** Scripts and other apps on your machine can use the same models through a [local API](#use-your-models-outside-cursor).
- **Commit messages from your model**, with a prompt you can edit.

## How it works

```text
                        Cursor
                          │  *.cursor.sh traffic, through a local proxy
                          ▼
              Cursor Byok Lite (127.0.0.1)
                          │
          ┌───────────────┴────────────────┐
          │ your model                     │ official model, Tab,
          ▼                                ▼ everything else
  the provider you configured          Cursor's servers
```

The choice is made for each agent run, by the model you selected. Only `cursor.sh` hosts are decrypted, using a certificate authority generated on your computer. Other HTTPS traffic passes through the proxy unopened.

## Where your data goes

There is no server of ours. This is the full list of hosts the app contacts:

| Destination | When | What is sent |
| --- | --- | --- |
| Your model provider | You run one of your models | The conversation, including code the agent has read |
| `*.cursor.sh` | Official models, Tab, and Cursor's other features | What Cursor itself sends |
| ChatGPT, xAI, or Google | You use the matching plugin | Sign-in, model list, quota, and model requests |
| Public search engines and web pages | The agent searches or opens a page | The query or the page address |
| Hugging Face | First semantic code search | Nothing about you or your code; downloads the index model |
| GitHub | You initialize plugins | Nothing about you or your code; downloads the Deno runtime |

> [!NOTE]
> Takeover does not make Cursor offline. Tab and Cursor's own features still talk to Cursor's servers.

Settings, keys, and history live in `~/.cursor-byok-v3`. Treat that folder as a secret. Full request and response bodies are saved only if you turn on **Detailed mode**.

## Install

Take the file for your system from the [latest release](https://github.com/aursov/cursor-byok-lite/releases/latest):

| System | File ending |
| --- | --- |
| Windows, installer | `windows-x64-setup.exe` |
| Windows, no installation | `windows-x64-portable.zip` |
| macOS, Apple silicon | `macos-apple-silicon.app.tar.gz` |
| macOS, Intel | `macos-intel.app.tar.gz` |
| Debian, Ubuntu | `linux-x64.deb` |
| Fedora, RHEL | `linux-x64.rpm` |

The builds are not signed with a paid certificate, so Windows SmartScreen or macOS Gatekeeper may warn you. If macOS refuses to open the app, move it to Applications and run:

```bash
xattr -dr com.apple.quarantine "/Applications/Cursor Byok Lite.app"
```

The app does not update itself. New versions appear on the releases page.

## First run

1. Open **Cursor** in the sidebar and click **Initialize CA**. Run the command the app shows you so the system trusts the certificate, then refresh.
2. Click **+**, fill in the model, and choose **Save and test**. You will see the latency, speed, and the model's reply.
3. Save your work in Cursor. The next step force-closes it.
4. Turn on **Enable Cursor takeover** and start Cursor again.
5. Open a new chat and pick your model.

You do not need a Cursor account for your own models. Sign in if you also want official models or Tab.

![Model list with takeover turned on](./images/models-en.png)

## Models

| Model family | Type | Protocol |
| --- | --- | --- |
| Claude | Anthropic | Messages |
| GPT | OpenAI | Responses |
| Most others | OpenAI | Chat Completions |

- **Server address** is the provider's base URL; the app adds the standard path. If your provider uses an unusual path, turn on **Use complete request URL** and paste the whole address.
- **Model name** is the provider's model ID. **Fetch models** loads the list for you.
- There are presets for GLM, Kimi, DeepSeek, Volcengine Ark, and MiniMax.
- Each model can have its own context window, output limit, reasoning effort, headers, and extra request parameters.

### Use an account instead of a key

Open **Plugins**, initialize the plugin runtime, and add an account:

| Plugin | Account |
| --- | --- |
| Codex | ChatGPT |
| Grok | Grok |
| Antigravity | Google |

The plugin loads the models available to the account and shows the remaining quota. Check the provider's terms first: some restrict using a subscription outside their own apps.

### Use your models outside Cursor

Turn on **External API** in **Settings** and set a key. The address is shown there.

```bash
curl http://127.0.0.1:PORT/byok/v1/chat/completions \
  -H "Authorization: Bearer YOUR_KEY" \
  -H "Content-Type: application/json" \
  -d '{"model": "MODEL_ID", "messages": [{"role": "user", "content": "Hello"}]}'
```

`/byok/v1/models` lists the model IDs. `/responses` and `/messages` work too, so both OpenAI and Anthropic clients can connect.

## What changes on your computer

| What | Details | How to undo it |
| --- | --- | --- |
| Trusted certificate | `Cursor Byok Lite Local CA`; its private key stays in `~/.cursor-byok-v3/ca` | Remove it from the system certificate store |
| Cursor's `settings.json` | Proxy and HTTP options are set while takeover is on | Turn takeover off or quit the app |
| Cursor sign-in | A local placeholder account is added only if you are signed out | Sign in to Cursor |

> [!WARNING]
> Takeover rewrites `settings.json`, so comments in it are lost, and an existing `http.proxy` or `http.noProxy` value is not restored. Back the file up if you need them. If you reach the internet through a proxy, set it under **Outbound proxy** in the app.

## Limits

- Tab works only through a signed-in Cursor account. Your own models cannot serve it.
- The agent cannot generate images when it runs on your model.
- Commit messages go to Cursor until you choose a model under **Commit message**.
- A Cursor update can change its protocol and break takeover until this app catches up. If that happens, turn takeover off and [open an issue](https://github.com/aursov/cursor-byok-lite/issues).

## Differences from cursor-byok

This is a fork of [leookun/cursor-byok](https://github.com/leookun/cursor-byok), which did the hard work of implementing Cursor's protocol. The fork exists to remove everything between you and your provider. The table compares it with the original code at the point where it was forked:

| | Original | Lite |
| --- | --- | --- |
| Tab and file sync | Sent to `tab.leokun.cn` by default, with your Cursor token | Straight to Cursor |
| Ads | Loaded from `tab.leokun.cn` with an installation ID, OS, version, and language | None |
| Updates | Built-in updater | You decide when to download |
| Interface languages | English, Portuguese, Chinese | The same, plus Russian |

**Less work in the background** (versions after 0.9.6). Call history keeps the same detail, but the app does less to produce it:

| | Original | Lite |
| --- | --- | --- |
| Conversation during an agent run | Reloaded from SQLite for every model call | Loaded once, then kept in memory |
| Streamed replies | Written to disk every 50 ms | Written every 250 ms |
| Log | A line for every request forwarded to Cursor | Errors only for forwarded requests |
| Opening the window | Every page is loaded at once, plus an 11 MB font | Pages load when you open them; the font is gone |
| Call list refresh | Redraws every open page | Redraws only the call list |

**Moving from the original:** both apps use the same data folder, so your models and history carry over. Databases up to version 1.1.22 are supported. Quit the original and copy `~/.cursor-byok-v3` first: the database is upgraded on first launch, and the original may not open it afterwards.

## Build from source

You need Rust, Node.js 22, and the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
git clone https://github.com/aursov/cursor-byok-lite.git
cd cursor-byok-lite
npm --prefix apps/desktop install
make build-desktop
```

| Command | What it does |
| --- | --- |
| `make build-desktop` | Builds the app and its installer |
| `make dev-desktop` | Runs the app with live reload. Takeover is disabled so development cannot close your Cursor |
| `make check` | Formatting, Clippy, tests, type checks, and the frontend build |

```text
apps/desktop/          desktop app: React interface and Tauri shell
server/                gateway: Cursor protocol, agent runs, providers, plugins, SQLite
crates/semble-core/    local semantic code search
protocols/cursor/      Cursor protocol definitions
support/               protocol tools and benchmarks
```

## License

[MIT](./LICENSE). An independent project, not affiliated with Cursor. Your model provider may charge for usage.
