---
id: "S-accounts"
종류: "스펙"
상태: "확정"
title: "accounts"
applies_to: ["accounts"]
checks: ["accounts-option-illegal"]
근거:
  - "./dev build/abacus -f full.dat accounts --tree → `Error: Illegal option --tree`, 코드 1 (재실행)"
  - "./dev build/abacus -f full.dat accounts | grep -c Misc → 1 (재실행; Misc 거래가 0 금액인데도 나온다)"
기댄 것: ["facts/zero-hidden.md"]
---

- `--tree`, `--used` 는 없는 옵션이다: `Error: Illegal option --tree`, 코드 1.
- `accounts` 는 금액을 보지 않으므로 0 금액 필터를 받지 않는다. `accounts` 와 `accounts --empty` 가 `Expenses:Misc` 를 둘 다 낸다.
