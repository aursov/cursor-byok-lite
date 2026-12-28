# cursor-byok-lite

Local gateway for Cursor. The gateway, API keys, and settings stay on this machine. Model requests go to the OpenAI- or Anthropic-compatible APIs you configure.

![Overview](./images/en-home-1.png)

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

![Add model](./images/en-model-1.png)

| Family | Type | Protocol |
| --- | --- | --- |
| Claude | Anthropic | Messages API |
| GPT / OpenAI | OpenAI | Responses API |
| Other | OpenAI | Chat Completions API |

**Server address** is the provider base URL, or a complete request URL if **Use complete request URL** is on. **Model name** is the provider model ID.

## TAB

Tab completion uses a separate TAB service. In **System settings → TAB settings**:

- **Use public service** — default
- **Direct** — official TAB for the current Cursor account
- **Custom** — your own TAB server address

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
