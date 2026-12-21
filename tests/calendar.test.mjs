import test from "node:test";
import assert from "node:assert/strict";
import { addDays, calendarPeriodDays, getCalendarRange, localDateKey } from "../src/lib/calendar.ts";

const anchor = new Date(2026, 11, 30, 14, 20);
const keys = (dates) => dates.map(localDateKey);

test("two-day agenda starts on the selected local day", () => {
  const range = getCalendarRange(anchor, "agenda2");
  assert.deepEqual(keys(range.days), ["2026-12-30", "2026-12-31"]);
  assert.equal(range.start.getHours(), 0);
  assert.equal(range.end.getTime(), new Date(2027, 0, 1).getTime() - 1);
  assert.equal(calendarPeriodDays("agenda2"), 2);
});

test("seven-day agenda crosses the year without shifting to Monday", () => {
  const range = getCalendarRange(anchor, "agenda7");
  assert.equal(range.days.length, 7);
  assert.equal(localDateKey(range.days[0]), "2026-12-30");
  assert.equal(localDateKey(range.days[6]), "2027-01-05");
  assert.equal(calendarPeriodDays("agenda7"), 7);
});

test("week starts on Monday, unlike rolling agenda", () => {
  const range = getCalendarRange(anchor, "week");
  assert.equal(localDateKey(range.days[0]), "2026-12-28");
  assert.equal(localDateKey(range.days[6]), "2027-01-03");
  assert.equal(calendarPeriodDays("week"), 7);
});

test("month grid contains exactly six weeks", () => {
  const range = getCalendarRange(new Date(2024, 1, 29), "month");
  assert.equal(range.cells.length, 42);
  assert.equal(localDateKey(range.cells[0]), "2024-01-29");
  assert.ok(keys(range.cells).includes("2024-02-29"));
  assert.equal(range.end.getTime(), addDays(range.cells[41], 1).getTime() - 1);
});

test("day ranges respect local midnight and leave the anchor unchanged", () => {
  const range = getCalendarRange(anchor, "day");
  assert.deepEqual(keys(range.days), ["2026-12-30"]);
  assert.equal(range.end.getTime(), new Date(2026, 11, 31).getTime() - 1);
  assert.equal(anchor.getHours(), 14);
});

test("calendar days remain contiguous across daylight-saving changes", () => {
  const range = getCalendarRange(new Date(2026, 2, 7, 14), "agenda7");
  assert.deepEqual(keys(range.days), [
    "2026-03-07", "2026-03-08", "2026-03-09", "2026-03-10",
    "2026-03-11", "2026-03-12", "2026-03-13",
  ]);
  assert.ok(range.days.every((date) => date.getHours() === 0));
});
