# Cursor Byok Lite

[English](./README.md)

Локальный шлюз для Cursor. Шлюз, API-ключи и настройки остаются на этой машине. Запросы к моделям идут в OpenAI- или Anthropic-совместимые API, которые вы настроите.

![Overview](./images/en-home-1.png)

## Отличия от cursor-byok leokun

Этот форк не обращается к leokun.

В оригинале TAB по умолчанию шёл на `tab.leokun.cn`. Этот релей пересылал TAB и FileSync, включая токен `Authorization` Cursor, на сервер leokun. При открытии или фокусе UI приложение также запрашивало рекламу с того же хоста (installation ID, ОС, версия приложения, локаль). Меню открывало `docs.leokun.cn`, а приложение проверяло обновления на `github.com/leookun/cursor-byok/releases`.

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

Нет публичного или своего TAB-релея, нет рекламы, нет ссылки на документацию leokun и нет встроенного обновления. Локально подставленный аккаунт Cursor не может обслуживать TAB.

## Запуск

```bash
git clone https://github.com/aursov/cursor-byok-lite.git
cd cursor-byok-lite
npm --prefix apps/desktop install
make dev-desktop
```

1. Откройте **Cursor** в разделе **Models**. Инициализируйте и доверьте локальный CA.
2. Добавьте модель, затем нажмите **Save and test**.
3. Включите **Enable Cursor takeover**.
4. Откройте новый диалог в Cursor и выберите настроенную модель.

**Auto** использует официальные модели Cursor. Войдите в свой аккаунт Cursor, если хотите видеть официальные и локальные модели рядом.

## Models

| Семейство | Тип | Протокол |
| --- | --- | --- |
| Claude | Anthropic | Messages API |
| GPT / OpenAI | OpenAI | Responses API |
| Other | OpenAI | Chat Completions API |

**Server address** — базовый URL провайдера или полный URL запроса, если включён **Use complete request URL**. **Model name** — идентификатор модели у провайдера.

## Plugins

Главная польза встроенных плагинов — тратить уже включённую квоту аккаунта: ChatGPT, Grok или Google. Для этого не нужен отдельный API-ключ и отдельная оплата за токены.

Дополнительно они дают вход через OAuth, список моделей аккаунта и показ остатка лимита. Если у вас уже есть API-ключи и вас устраивает оплата API, плагины для этого не нужны.

## TAB

Автодополнение Tab использует официальный Cursor TAB текущего аккаунта Cursor. Локально подставленный аккаунт Cursor не может обслуживать TAB.

## Репозиторий

```text
apps/desktop/          desktop UI and Tauri shell
server/                local gateway, runtime, providers, SQLite
crates/semble-core/    local code index and search
protocols/cursor/      Cursor protocol definitions
support/               protocol tools and benchmarks
```

## Разработка

```bash
make check
make build-desktop
```

Нужны Rust, Node.js и Tauri 2.

## Лицензия

[MIT](./LICENSE)
