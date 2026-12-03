import type { DurationUnit } from "../../bindings";
import { SelectOption } from "../primitives/Select";

export const NEVER_OPTION_VALUE = "never";

const MINUTES_PER_HOUR = 60;
const MINUTES_PER_DAY = 24 * MINUTES_PER_HOUR;

export function formatMinutes(minutes: number): string {
  if (minutes % MINUTES_PER_DAY === 0) {
    const days = minutes / MINUTES_PER_DAY;
    return days === 1 ? "1 day" : `${days} days`;
  }
  if (minutes % MINUTES_PER_HOUR === 0) {
    const hours = minutes / MINUTES_PER_HOUR;
    return hours === 1 ? "1 hour" : `${hours} hours`;
  }
  return `${minutes} min`;
}

export function buildDurationOptions(
  presetMinutes: number[],
  currentMinutes: number | null,
  includeNever: boolean,
): SelectOption<string>[] {
  const minutes = [...presetMinutes];
  if (currentMinutes !== null && !minutes.includes(currentMinutes)) {
    minutes.push(currentMinutes);
    minutes.sort((first, second) => first - second);
  }
  const options = minutes.map((value) => ({ value: String(value), label: formatMinutes(value) }));
  return includeNever ? [{ value: NEVER_OPTION_VALUE, label: "Never" }, ...options] : options;
}

export function resolveDurationUnit(minutes: number): DurationUnit {
  return minutes % MINUTES_PER_HOUR === 0 ? "hours" : "minutes";
}
