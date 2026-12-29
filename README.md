# Cursor Byok Lite

[Русский](./README-RU.md)

Local gateway for Cursor. The gateway, API keys, and settings stay on this machine. Model requests go to the OpenAI- or Anthropic-compatible APIs you configure.

![Overview](./images/en-home-1.png)

## Differences from leokun's cursor-byok

This fork does not contact leokun.

The original defaulted TAB to `tab.leokun.cn`. That relay forwarded TAB and FileSync, including the Cursor `Authorization` token, to leokun's server. Opening or focusing the UI also fetched ads from the same host (installation ID, OS, app version, locale). The menu opened `docs.leokun.cn`, and the app checked `github.com/leookun/cursor-byok/releases` for updates.

```text
original:
  takeover + TAB public ──► tab.leokun.cn   (TAB, FileSync, Cursor token)
  UI open/focus         ──► tab.leokun.cn   ads
  User guide            ──► docs.leokun.cn
  start/focus           ──► GitHub updater

this fork:
  Cursor TAB            ──► api2.cursor.sh  (signed-in Cursor account only)
  UI                    ──► local /__byok-api__
```

There is no public or custom TAB relay, no ads, no leokun docs link, and no in-app updater. A local injected Cursor account cannot serve TAB.

## Start

```bash
git clone https://github.com/aursov/cursor-byok-lite.git
cd cursor-byok-lite
npm --prefix apps/desktop install
make dev-desktop
```

1. Open **Cursor** under **Models**. Initialize and trust the local CA.
2. Add a model, then **Save and test**.
3. Turn on **Enable Cursor takeover**.
4. Open a new Cursor conversation and select the configured model.

**Auto** uses official Cursor models. Sign in with your own Cursor account if you want official and local models side by side.

## Models

| Family | Type | Protocol |
| --- | --- | --- |
| Claude | Anthropic | Messages API |
| GPT / OpenAI | OpenAI | Responses API |
| Other | OpenAI | Chat Completions API |

**Server address** is the provider base URL, or a complete request URL if **Use complete request URL** is on. **Model name** is the provider model ID.

## Plugins

The main benefit of the built-in plugins is spending the quota already included with a ChatGPT, Grok, or Google account. This does not require a separate API key or separate per-token billing.

They also provide OAuth sign-in, the account model list, and remaining quota. If you already have API keys and API billing is fine, plugins are not needed for that.

## TAB

Tab completion uses official Cursor TAB for the current Cursor account. A local injected account cannot serve TAB.

## Repository

```text
apps/desktop/          desktop UI and Tauri shell
server/                local gateway, runtime, providers, SQLite
crates/semble-core/    local code index and search
protocols/cursor/      Cursor protocol definitions
support/               protocol tools and benchmarks
```

## Develop

```bash
make check
make build-desktop
```

Needs Rust, Node.js, and Tauri 2.

## License

[MIT](./LICENSE)
