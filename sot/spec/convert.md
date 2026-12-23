---
id: "S-convert"
종류: "스펙"
상태: "확정"
title: "convert"
applies_to: ["convert"]
checks: []
근거:
  - "./dev (이전 세션 기록) abacus -f ok.dat convert (ok.dat 은 CSV 가 아님) → `While parsing CSV line:` + `Error: CSV line is missing a date field`, 코드 1"
기댄 것: []
---

- CSV 가 아닌 입력을 주면 `While parsing CSV line:` 문맥과 `Error: CSV line is missing a date field`, 코드 1.
- 비교 항목이 없다. 정상 CSV 변환은 확인하지 않았다.
