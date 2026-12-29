import { invoke, isTauri } from "@tauri-apps/api/core";
import type { Locale } from "../../i18n/runtime";

export function syncTrayLocale(locale: Locale): void {
  if (!isTauri()) return;
  void invoke("set_tray_locale", { locale }).catch(() => {});
}
