import type { Ecosystem, Method } from "./types";

export const THEME_VALUES = ["office", "green", "graphite"] as const;
export const FONT_VALUES = ["modern", "system", "classic"] as const;
export const ECOSYSTEM_VALUES = ["r", "r-binary", "pip", "conda"] as const;
export const METHOD_VALUES: readonly Method[] = [
  "auto",
  "privateMirror",
  "devtools",
  "remotes",
  "github",
  "base",
  "version",
  "biocManager",
  "checkSystem",
];

function storage(): Storage | null {
  try {
    return typeof window === "undefined" ? null : window.localStorage;
  } catch {
    return null;
  }
}

export function readPreference(key: string, fallback: string): string {
  try {
    return storage()?.getItem(key) ?? fallback;
  } catch {
    return fallback;
  }
}

export function writePreference(key: string, value: string): boolean {
  try {
    const target = storage();
    if (!target) return false;
    target.setItem(key, value);
    return true;
  } catch {
    return false;
  }
}

export function readEnumPreference<T extends string>(
  key: string,
  values: readonly T[],
  fallback: T,
): T {
  const value = readPreference(key, fallback);
  return values.includes(value as T) ? value as T : fallback;
}

export function readIntegerPreference(
  key: string,
  min: number,
  max: number,
  fallback: number,
): number {
  const value = Number(readPreference(key, ""));
  return Number.isInteger(value) && value >= min && value <= max ? value : fallback;
}

export function readLineListPreference(key: string, fallback: readonly string[]): string[] {
  const value = readPreference(key, "");
  return value ? value.split("\n") : [...fallback];
}

export function isEcosystem(value: string): value is Ecosystem {
  return ECOSYSTEM_VALUES.includes(value as Ecosystem);
}
