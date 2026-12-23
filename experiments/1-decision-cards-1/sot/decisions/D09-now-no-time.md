---
id: "D09"
kind: "decision"
status: "confirmed"
title: "--now 는 시각이 붙은 값을 받지 못한다 (원본과 소스가 다름)"
paths: ["--now", "TZ", "eval today·now", "-p \"this month\""]
evidence: ["src/report.h:1045-1060", "src/times.cc:423-440", "src/times.cc:2353-2358"]
---

# D09 `--now`

**결정** 소스는 `날짜 시각` / `날짜@시각` 을 받을 것처럼 쓰여 있지만 **원본은 받지 못한다**. 시각이 붙으면 아래 오류를 그대로 낸다. 날짜만 주면 그날 00:00:00 이다. 따라서 `TZ` 를 바꿔 `--now` 시각을 읽는 항목(`found-tz_*`)은 대부분 오류 출력이 기대값이다.

**이유** 소스대로 구현하면 정상 출력이 나와 기대값과 어긋난다.

**확인** (TZ=Asia/Seoul, 오류는 표준 오류 rc=1)
```
--now "2024-03-15 23:30:00" eval today   -> Error: Invalid char ':'
--now "2024/03/15 23:30:00" / "23:30"    -> Error: Invalid char ':'
--now "2024/03/15@23:30:00"              -> Error: Invalid date: 2024/03/15@23:30:00
--now "2024-03-15T23:30:00"              -> Error: Invalid date: 2024-03-15T23:30:00
--now garbage                            -> Error: Unexpected date period token 'garbage'
--now ""                                 -> While parsing option '--now'
                                            Error: Could not determine beginning of period ''
--now 2024-03-15 eval now                -> 2024/03/15 00:00:00
--now 2024-07-04 eval today              -> 2024/07/04     (=옵션도 동일)
```
`-p "this month"` 와 함께 쓴 `found-tz_period` 도 같은 `Invalid char ':'` 로 끝난다. 존재하지 않는 `TZ` 이름은 오류 없이 지나간다 (`TZ=Nope/Zone --now 2024-07-04 eval now` → `2024/07/04 00:00:00`).
