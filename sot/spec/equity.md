---
id: "S-equity"
종류: "스펙"
상태: "확정"
title: "equity"
applies_to: ["equity"]
checks: ["cmd-equity"]
근거:
  - "./dev (이전 세션 기록) abacus -f full.dat equity Savings → `2024/03/05 Opening Balances` (날짜가 마지막 거래 날짜)"
기댄 것: []
---

- 헤더 날짜는 **마지막 거래의 날짜**, 수취인은 `Opening Balances`.
- 그 밖은 [questions/O03-unprobed-commands.md](../questions/O03-unprobed-commands.md).

# 추가로 확인한 것 (compare/full/equity)
- 결과는 `print` 와 같은 모양의 거래 하나다. 계정마다(가상 게시물은 따로) 합계를 낸 게시물 + `Equity:Opening Balances` 에 상품별 합계의 부호 반대 게시물. 계정은 이름순, 상품은 상품 순서.
- 날짜는 **0 금액까지 포함한** 대상 게시물 중 가장 늦은 날짜다 (`equity` 전체 → 마지막 0 금액 거래의 날짜).
- 환산 옵션(`-V`, `-X`)은 무시된다. `--invert` 는 부호를 한 번만 바꾼다. 가상 `(…)` 게시물은 균형 합계에 안 들어간다.
- 게시물이 두 개이고 같은 상품이면 둘째 금액은 `print` 규칙대로 생략된다. 대상이 없으면 아무것도 안 낸다.
