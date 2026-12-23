---
id: "S-stats"
종류: "스펙"
상태: "확정"
title: "stats"
applies_to: ["stats"]
checks: ["cmd-stats-now"]
근거:
  - "./dev (이전 세션 기록) abacus -f full.dat stats --now 2024/03/25 → `Days since last post:        5`"
  - "./dev (이전 세션 기록) abacus -f a.dat --now 2026/12/23 stats → 마지막 게시물이 미래(2999)여도 `Days since last post` 는 오늘 이전 가장 늦은 날짜로 센다"
  - "./dev (이전 세션 기록) 하루당 게시물 수는 유효 2자리 `%g` (`2.2e-05`)"
기댄 것: []
---

- 시간 의존 값은 `--now` 를 따라 결정적이다. `--now` 가 없으면 오늘 날짜에 의존한다.
- `Days since last post`: 미래 날짜 게시물은 건너뛰고 오늘 이전 가장 늦은 날짜로 센다.
- 하루당 게시물 수는 유효 2자리 `%g`.
- 파일 목록은 게시물의 원본 파일 경로 (비어 있지 않은 것, 정렬). 절대 경로가 실행마다 달라지므로 비교 항목은 `sed` 로 앞을 자른다.
