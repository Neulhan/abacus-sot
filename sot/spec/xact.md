---
id: "S-xact"
종류: "스펙"
상태: "확정"
title: "xact, draft"
applies_to: ["xact", "draft"]
checks: ["cmd-xact", "cmd-draft"]
근거:
  - "./dev (이전 세션 기록) abacus -f full.dat xact 2024/04/01 Test Assets:Bank:Checking 5 Expenses:Misc → 금액이 `$5.000`"
기댄 것: ["facts/precision.md"]
---

- 새 거래의 금액은 장부에서 배운 상품 정밀도로 찍힌다 (`5` → `$5.000`, [facts/precision.md](../facts/precision.md)).
- `draft` 의 내용은 비교 항목 `cmd-draft` 만 있고 따로 확인한 것이 없다 ([questions/O03-unprobed-commands.md](../questions/O03-unprobed-commands.md)).
