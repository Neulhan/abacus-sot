#!/usr/bin/env bash
M="bash /work/.scratch/mk.sh"
N='--now=2024/06/15'
$M period monthly-from - '"$ABACUS" period "monthly from 2024/01"' 40
$M period weekly - '"$ABACUS" '$N' period weekly' 40
$M period every-2-weeks - '"$ABACUS" '$N' period "every 2 weeks"' 40
$M period last-month - '"$ABACUS" '$N' period "last month"' 40
$M period this-year - '"$ABACUS" '$N' period "this year"' 40
$M period explicit-range - '"$ABACUS" period "2024/01/01 to 2024/03/01"' 40
$M period in-month - '"$ABACUS" period "in 2024/05"' 40
$M period quarterly - '"$ABACUS" '$N' period quarterly' 40
$M period month-name - '"$ABACUS" '$N' period "from march to june"' 40
$M period ago - '"$ABACUS" '$N' period "3 months ago"' 40
$M period yearly-until - '"$ABACUS" period "yearly until 2026"' 40
$M period every-day - '"$ABACUS" '$N' period "every 10 days from 2024/06/01 to 2024/06/30"' 40
$M period bimonthly - '"$ABACUS" '$N' period bimonthly' 40
$M period year-only - '"$ABACUS" period 2024' 40
$M period bad-token - '"$ABACUS" period "foo bar"' 40
$M period no-args - '"$ABACUS" period' 40
$M period since - '"$ABACUS" '$N' period "since 2024/04"' 40
$M period next-week - '"$ABACUS" '$N' period "next week"' 40
$M period start-of-week - '"$ABACUS" '$N' --start-of-week=1 period weekly' 40
$M period date-slash-dash - '"$ABACUS" period "from 2024-02-10 to 2024-02-20"' 40
