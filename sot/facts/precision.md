---
id: "F-precision"
종류: "사실"
상태: "확정"
title: "금액 표시 자릿수는 상품별 최대 정밀도이고, 0 은 상품 없이 `0`"
applies_to: ["balance", "register", "print", "prices", "xact"]
checks: ["bal-empty-zero", "cmd-print", "cmd-print-raw", "usd-suffix", "bal-flat"]
근거:
  - "./dev build/abacus -f full.dat bal -E → `$264.995`, `EUR 400.00` (재실행: `$` 3자리, EUR 2자리)"
  - "./dev (이전 세션 기록) bal (장부에 `$1,000.00`, `$42.50`, `$7.505`) → 모든 `$` 가 3자리 `$264.995`, `$-1,000.000`"
  - "./dev (이전 세션 기록) bal -E → 0 금액 계정이 `$0.000`"
  - "./dev (이전 세션 기록) reg Misc --empty → 금액 열이 `0` (상품 없는 0)"
  - "./dev (이전 세션 기록) print → 입력 `$1,000.00` 이 `$1,000.000`; print --raw 는 입력 그대로"
  - "./dev (이전 세션 기록) usd.dat print (`1,000.50 USD`, `USD 2.5`) → `1,000.50 USD` / `2.50 USD`"
  - "./dev (이전 세션 기록) -X EUR → 소수 2자리(EUR 정밀도), 천 단위 구분 없음 (`EUR -1369.57`)"
기댄 것: []
---

- 정밀도는 상품 하나당 하나다. **장부를 다 읽은 뒤** 값이 모든 출력에 적용된다 (파일 뒤쪽 `$7.505` 가 앞쪽 `$1,000.00` 의 출력 자릿수까지 바꾼다).
- 기호 위치·구분 문자(`,`)도 상품의 속성이다 (금액 하나의 속성이 아님). 어느 표기가 이기는지는 `usd-suffix` 외에 확인하지 않았다 ([questions/O03-unprobed-commands.md](../questions/O03-unprobed-commands.md)).
- 0 금액은 `--empty` 일 때 방문한 상품의 정밀도로 `$0.000`, 합계가 0 이면 상품 없이 `0`.
- 반올림 경계(`…5`)는 [questions/O04-rounding-boundary.md](../questions/O04-rounding-boundary.md).
