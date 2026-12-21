/** Local calendar dates and view ranges shared by the planning components. */
export type CalendarViewMode = "month" | "week" | "day" | "agenda2" | "agenda7";

const pad = (value: number) => String(value).padStart(2, "0");

export function localDateKey(date: Date): string {
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

export function addDays(date: Date, count: number): Date {
  const result = new Date(date);
  result.setDate(result.getDate() + count);
  return result;
}

export function startOfDay(date: Date): Date {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate());
}

export function startOfWeek(date: Date): Date {
  return addDays(startOfDay(date), -((date.getDay() + 6) % 7));
}

export function calendarPeriodDays(mode: CalendarViewMode): number {
  return mode === "week" || mode === "agenda7" ? 7 : mode === "agenda2" ? 2 : 1;
}

export function getCalendarRange(anchor: Date, mode: CalendarViewMode) {
  const start = mode === "month"
    ? startOfWeek(new Date(anchor.getFullYear(), anchor.getMonth(), 1))
    : mode === "week" ? startOfWeek(anchor) : startOfDay(anchor);
  const count = mode === "month" ? 42 : calendarPeriodDays(mode);
  const dates = Array.from({ length: count }, (_, i) => addDays(start, i));
  // The occurrence expansion API accepts inclusive range bounds.
  const end = new Date(addDays(start, count).getTime() - 1);
  return {
    start,
    end,
    cells: mode === "month" ? dates : [],
    days: mode === "month" ? [] : dates,
  };
}
