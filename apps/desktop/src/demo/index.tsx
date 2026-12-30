import { installDemoApi } from "./api";

installDemoApi();

const params = new URLSearchParams(window.location.search);
const requestedLocale = params.get("locale");
const locale = requestedLocale === "zh-CN" || requestedLocale === "pt-BR" || requestedLocale === "ru-RU" || requestedLocale === "en-US"
  ? requestedLocale
  : "en-US";
const theme = params.get("theme") === "default-light" ? "default-light" : "default-dark";

document.documentElement.dataset.platform = "macos";
localStorage.setItem("cursor-byok.locale", locale);
localStorage.setItem("cursor-byok.theme", theme);

void import("../index");
