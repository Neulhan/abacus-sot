---
id: D10
type: decision
status: confirmed
title: 값이 0 인 행은 --empty 없이는 register·print·balance 에서 사라진다
applies_to: [register, print, balance, accounts]
evidence:
  - "./dev abacus -f full.dat reg Misc → 출력 없음, 코드 0 (Misc 거래는 `$0.00` 두 줄)"
  - "./dev abacus -f full.dat reg Misc --empty → `24-Mar-20 Zero                  Expenses:Misc                     0            0`"
  - "./dev abacus -f full.dat print Misc → 출력 없음, 코드 0"
  - "./dev abacus -f full.dat bal Misc → 출력 없음; bal -E 는 `$0.000    Misc` 를 보인다"
  - "./dev abacus -f full.dat accounts --empty 와 accounts 는 Expenses:Misc 를 둘 다 낸다 (accounts 는 금액을 안 본다)"
checks: [reg-zero-hidden, cmd-print-zero-hidden, bal-empty-zero]
---

# 결정
0 금액 행(거래 전체가 0 이어도)은 `--empty`(`-E`) 없이는 출력되지 않고, 오류도 아니다. `accounts` 는 이 필터를 받지 않는다(`accounts` 가 `Expenses:Misc` 를 낸다). 기준 세션 기록에 따르면 판정은 `output_rounding` 소스(표시 정밀도 반올림 후 0)에 있다. 반올림 경계는 [O04](../open/O04-rounding-boundary.md).
