# Calendar functions

Use `Week(date)` for the ISO 8601 week number; `WeekOfYear(date)` is an alias. Weeks start on Monday. Week 1 contains January 4 (or the first Thursday). The result is 1 through 53; the ISO week-year can differ from the calendar year. Gregorian leap years follow the divisible-by-4, century, and divisible-by-400 rules.

```vb
Print Week(DateNumber(2024, 2, 29))
Print Week(CDate("2021-01-01"))
Print WeekOfYear(CDate("2024-12-30"))
```

Output: 9, 53, 1.

`Weekday(date [, firstDayOfWeek])` returns 1 through 7. First day defaults to Sunday (1); Monday is 2. `WeekdayName(weekday [, abbreviate [, firstDayOfWeek]])` and `MonthName(month [, abbreviate])` use English names with optional three-letter abbreviations. Invalid weekday/month indices fail.

`DateAdd(interval, number, date)`, `DateDiff(interval, first, second)` and `DatePart(interval, date)` use XPscript interval names:

| Interval | DateAdd | DateDiff | DatePart |
|---|---|---|---|
| yyyy | years | year boundaries | year |
| q | quarters | quarter boundaries | quarter |
| m | months | month boundaries | month |
| y | days | elapsed days | day of year |
| d | days | elapsed days | day of month |
| w | days | elapsed weeks | Sunday-based weekday |
| ww | weeks | elapsed weeks | Sunday/FirstDay week number |
| h | hours | elapsed hours | hour |
| n | minutes | elapsed minutes | minute |
| s | seconds | elapsed seconds | second |

DateAdd adjusts month-end and leap-day dates to the last valid day. DateDiff truncates elapsed units toward zero, including negative differences. DatePart("ww", date) follows the XPscript Sunday-first rule, not ISO 8601; use Week for ISO weeks. DateAdd/DateDiff/DatePart interval names are case-insensitive. Timer or Timer() returns Double seconds since local midnight (0 inclusive, 86400 exclusive). Clock and date precision is milliseconds. Culture-dependent names and formatting remain pending.
