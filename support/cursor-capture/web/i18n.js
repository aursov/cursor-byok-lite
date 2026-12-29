// i18n.js provides protocol debugger messages and runtime locale switching.
const SOURCE_LOCALE = "zh-CN";
const DEFAULT_LOCALE = "en-US";
const STORAGE_KEY = "cursor-proxy-debugger:locale:v1";
const SUPPORTED_LOCALES = [SOURCE_LOCALE, DEFAULT_LOCALE];

const messages = {
  "zh-CN": await loadLocaleMessages(SOURCE_LOCALE),
  "en-US": {
    "app.title": "Cursor Protocol Debugger",
    "status.connecting": "Connecting",
    "status.running": "Service running",
    "status.stopped": "Service stopped",
    "actions.pause": "Pause UI updates",
    "actions.resume": "Resume UI updates",
    "actions.clear": "Clear",
    "actions.copy": "Copy",
    "actions.copied": "Copied",
    "language.label": "Interface language",
    "language.chinese": "Chinese",
    "language.english": "EN",
    "filters.region": "Request filters",
    "filters.urlPlaceholder": "Filter by URL, message type, or status",
    "filters.requestIdPlaceholder": "Filter by Request ID",
    "filters.conversation": "Query by Conversation ID",
    "filters.allConversations": "All conversations",
    "filters.endpoint": "Endpoint filter",
    "filters.all": "All",
    "filters.allMessageTypes": "All message types",
    "filters.selectedMessageTypes": "{count} message types",
    "filters.showOptions": "Show OPTIONS",
    "filters.sort": "Sort order",
    "filters.ascending": "Oldest first",
    "filters.descending": "Newest first",
    "count.requests": "{count} requests",
    "groups.conversation": "Conversation",
    "groups.unassigned": "Unassigned",
    "table.url": "URL",
    "table.message": "Message",
    "table.method": "Method",
    "table.status": "Status",
    "table.response": "Response",
    "table.duration": "Duration",
    "empty.waitingForCursor": "Waiting for requests from Cursor",
    "splitter.resize": "Resize details area",
    "selection.waiting": "No selection",
    "selection.prompt": "Select a request to inspect its details",
    "panel.request": "Request",
    "panel.response": "Response",
    "panel.requestDetails": "Request details",
    "panel.responseDetails": "Response details",
    "tabs.headers": "Headers",
    "tabs.body": "Body",
    "tabs.frames": "Frames",
    "tabs.raw": "Raw",
    "notices.noRequest": "No request content",
    "notices.noResponse": "No response content",
    "notices.noContent": "No content",
    "notices.noRaw": "No raw data",
    "notices.noBody": "No body available",
    "notices.noHeaders": "No headers",
    "notices.noFrames": "No complete frames received yet",
    "notices.unknown": "Unknown",
    "notices.truncated": "Raw body reached the local capture limit; forwarded data was not truncated",
    "connection.live": "Live connection",
    "connection.retrying": "Reconnecting live updates",
    "connection.refreshFailed": "Refresh failed: {message}",
    "connection.paused": "UI updates paused",
    "connection.connectFailed": "Connection failed: {message}",
    "state.pending": "Pending",
    "state.streaming": "Streaming",
    "state.completed": "Completed",
    "state.error": "Error",
  },
};

async function loadLocaleMessages(locale) {
  const response = await fetch(new URL(`./locales/${locale}.json`, import.meta.url));
  if (!response.ok) {
    throw new Error(`Failed to load locale ${locale}: ${response.status}`);
  }
  return response.json();
}

function matchLocale(locale) {
  const normalized = String(locale || "").trim().replaceAll("_", "-").toLowerCase();
  if (!normalized) return "";
  const exact = SUPPORTED_LOCALES.find((candidate) => candidate.toLowerCase() === normalized);
  if (exact) return exact;
  return normalized.split("-")[0] === "zh" ? SOURCE_LOCALE : normalized.split("-")[0] === "en" ? DEFAULT_LOCALE : "";
}

function resolveInitialLocale() {
  const stored = matchLocale(window.localStorage.getItem(STORAGE_KEY));
  if (stored) return stored;
  for (const candidate of navigator.languages || [navigator.language]) {
    const matched = matchLocale(candidate);
    if (matched) return matched;
  }
  return DEFAULT_LOCALE;
}

let currentLocale = resolveInitialLocale();

export function getLocale() {
  return currentLocale;
}

export function t(key, values = {}) {
  const template = messages[currentLocale]?.[key] || messages[SOURCE_LOCALE][key] || key;
  return template.replace(/\{(\w+)\}/g, (_match, name) => String(values[name] ?? ""));
}

export function translateDocument(root = document) {
  document.documentElement.lang = currentLocale;
  document.title = t("app.title");
  for (const element of root.querySelectorAll("[data-i18n]")) {
    element.textContent = t(element.dataset.i18n);
  }
  for (const [attribute, dataAttribute] of [
    ["aria-label", "i18nAriaLabel"],
    ["placeholder", "i18nPlaceholder"],
    ["title", "i18nTitle"],
  ]) {
    for (const element of root.querySelectorAll(`[data-${dataAttribute.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`)}]`)) {
      element.setAttribute(attribute, t(element.dataset[dataAttribute]));
    }
  }
}

export function setLocale(locale) {
  currentLocale = matchLocale(locale) || DEFAULT_LOCALE;
  window.localStorage.setItem(STORAGE_KEY, currentLocale);
  translateDocument();
  return currentLocale;
}
