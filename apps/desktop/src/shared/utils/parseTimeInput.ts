import aliases from "./parseTimeInput.aliases.json";

const RELATIVE_UNIT_MS: Record<string, number> = aliases.units;

function escapeRegex(value: string) {
  return value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function wordSet(values: string[]) {
  return new Set(values.map((value) => value.toLowerCase()));
}

const nowWords = wordSet(aliases.now);
const todayWords = wordSet(aliases.today);
const yesterdayWords = wordSet(aliases.yesterday);
const unitPattern = Object.keys(RELATIVE_UNIT_MS)
  .sort((left, right) => right.length - left.length)
  .map(escapeRegex)
  .join("|");
const agoPattern = aliases.ago.map(escapeRegex).join("|");
const relativePattern = new RegExp(
  `^(\\d+(?:\\.\\d+)?)\\s*(${unitPattern})\\s*(?:${agoPattern})$`,
);
const dateTokens = aliases.date;
const minuteBeforeDigit = new RegExp(`${escapeRegex(dateTokens.minute)}(?=\\d)`, "g");
const minuteAll = new RegExp(escapeRegex(dateTokens.minute), "g");

function localDate(parts: RegExpMatchArray) {
  const [, year, month, day, hour = "0", minute = "0", second = "0"] = parts;
  const value = new Date(+year, +month - 1, +day, +hour, +minute, +second);
  return value.getFullYear() === +year
    && value.getMonth() === +month - 1
    && value.getDate() === +day
    && value.getHours() === +hour
    && value.getMinutes() === +minute
    && value.getSeconds() === +second
    ? value.getTime()
    : null;
}

export function parseTimeInput(input: string, now = new Date()): number | null {
  const value = input.trim().toLowerCase();
  if (!value) return null;
  if (nowWords.has(value)) return now.getTime();

  if (todayWords.has(value)) {
    const start = new Date(now);
    start.setHours(0, 0, 0, 0);
    return start.getTime();
  }
  if (yesterdayWords.has(value)) {
    const start = new Date(now);
    start.setDate(start.getDate() - 1);
    start.setHours(0, 0, 0, 0);
    return start.getTime();
  }

  const relative = value.match(relativePattern);
  if (relative) return now.getTime() - Number(relative[1]) * RELATIVE_UNIT_MS[relative[2]];

  if (/^\d{10}$/.test(value)) return Number(value) * 1_000;
  if (/^\d{13}$/.test(value)) return Number(value);

  const normalized = value
    .replace(new RegExp(`${escapeRegex(dateTokens.year)}|/`, "g"), "-")
    .replaceAll(dateTokens.month, "-")
    .replaceAll(dateTokens.day, " ")
    .replaceAll(dateTokens.hour, ":")
    .replace(minuteBeforeDigit, ":")
    .replace(minuteAll, "")
    .replaceAll(dateTokens.second, "")
    .trim();
  const local = normalized.match(/^(\d{4})[-.](\d{1,2})[-.](\d{1,2})(?:[ t]+(\d{1,2})(?::(\d{1,2}))?(?::(\d{1,2}))?)?$/);
  if (local) return localDate(local);

  const parsed = Date.parse(value);
  return Number.isFinite(parsed) ? parsed : null;
}

export function formatTimeInput(date: Date) {
  const part = (number: number) => String(number).padStart(2, "0");
  return `${date.getFullYear()}-${part(date.getMonth() + 1)}-${part(date.getDate())} ${part(date.getHours())}:${part(date.getMinutes())}`;
}
