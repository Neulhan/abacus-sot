---
id: "F-zero-hidden"
종류: "사실"
상태: "확정"
title: "값이 0 인 행은 --empty 없이는 register·print·balance 에서 사라진다"
applies_to: ["register", "print", "balance", "accounts", "prices"]
checks: ["reg-zero-hidden", "cmd-print-zero-hidden", "bal-empty-zero"]
근거:
  - "./dev build/abacus -f full.dat reg Misc → 출력 없음, 코드 0 (재실행)"
  - "./dev (이전 세션 기록) reg Misc --empty → `24-Mar-20 Zero                  Expenses:Misc                     0            0`"
  - "./dev (이전 세션 기록) print Misc → 출력 없음, 코드 0; bal Misc → 출력 없음; bal -E 는 `$0.000    Misc`"
  - "./dev build/abacus -f full.dat accounts | grep -c Misc → 1 (재실행)"
기댄 것: ["facts/precision.md"]
---

- 거래 전체가 0 이어도 `--empty`(`-E`) 없이는 출력되지 않고, 오류도 아니다.
- `accounts` 는 이 필터를 받지 않는다.
- 판정은 `output_rounding` 소스 (표시 정밀도로 반올림한 뒤 0). 반올림 경계는 [questions/O04-rounding-boundary.md](../questions/O04-rounding-boundary.md).
