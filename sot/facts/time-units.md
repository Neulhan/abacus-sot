---
id: "F-time-units"
종류: "사실"
상태: "확정"
title: "시간 단위(h, m, s)는 읽을 때 초로 줄고, balance·register 에서만 큰 단위로 보인다"
applies_to: ["balance", "register", "budget", "cleared", "print", "csv", "equity", "select", "eval"]
checks: ["compare/full/timelog"]
근거:
  - "./dev build/abacus -f b.dat print / bal / reg (b.dat: `90m`, `2h`, `7200s`, `0.5h` 게시물) — compare/full/timelog 20개"
  - "src/session.cc (set_session_context 의 parse_conversion 두 줄), src/xact.cc (finalize 9단계의 in_place_reduce), src/report.cc (display_value)"
기댄 것: ["facts/precision.md"]
---

- 시작할 때 `1.0m = 60s`, `1.00h = 60m` 두 변환이 늘 들어 있다. 장부의 `m`, `h` 상품은 사용자가 쓴 것이어도 이 규칙을 탄다 (`5 m` 은 `300s`).
- 거래를 마무리할 때 모든 게시물 금액이 초로 줄어든다: 장부의 `90m` 은 `print` 에서 `5400s`. `eval '90m'` 도 `5400s`, 단위가 섞인 거래도 초로 맞춘다.
- `balance`(+`budget`, `cleared`)와 `register` 는 보여 줄 때 값(금액·합계)을 가장 큰 단위로 바꾼다 (`5400s` → `1.50h`, 1 보다 작아지기 전까지). `--base` 나 `-X` 가 있으면 초 그대로.
- `print`, `csv`, `equity`, `select`, `eval`, `xact` 는 큰 단위로 바꾸지 않는다.
- `pricemap` 은 h, m, s 를 꼭짓점으로 치지 않는다 (번호도 건너뜀).
- 알려진 차이: 타임로그 장부에 `bal -E` 를 쓰면 원본은 부모 계정 아래 자식 금액을 `1.51h` / `0s` 두 줄로 나눠 찍는다. 이쪽은 한 줄이다 (원인 모름).

- `--time-colon`: h/m 수량의 소수부가 `:분` 으로 보임 (`1.50h` → `1:30h`, 천 단위 구분자는 `:`). 분 = (소수 x 60 + 분모/2) / 분모, 소수 자릿수만큼 0 채움. compare/full/balance/time-colon-*.
