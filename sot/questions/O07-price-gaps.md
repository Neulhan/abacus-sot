---
id: "O07"
종류: "질문"
상태: "확인 전"
title: "prices 계열에서 D10 으로 다르게 둔 것 중 채점에 걸리는 것은 무엇인가"
applies_to: ["prices", "pricedb", "pricemap", "commodities"]
checks: ["cmd-prices"]
근거:
  - "./dev (이전 세션 기록) build/abacus -f a.dat prices -X EUR → 줄마다 `1 EUR` 로 환산되고 `<Adjustment>`/`<Revalued>` 줄이 끼어든다"
기댄 것: ["decisions/D10-prices-deviations.md"]
주인: "늘한"
확정한 사람: ""
---

# 모르는 것
`prices -X`, `-Q` 경고 줄 수, `D` 숫자만 지시어, `commodities` 의 선언만 된 상품이 채점 대상인지. 대상이면 D10 을 뒤집어야 한다.

# 정해지기 전까지 해도 되는 것
- D10 대로 `prices -X/-V` 는 줄을 바꾸지 않는다. 쓰기 전에 원본으로 한 번 더 확인한다.
- 시세 스크립트는 실행하지 않는다 (외부 명령 금지).
