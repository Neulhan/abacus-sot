---
id: "D10"
종류: "결정"
상태: "확인 전"
title: "prices 계열에서 원본과 다르게 둔 것"
applies_to: ["prices", "pricedb", "pricemap", "commodities", "balance"]
checks: ["cmd-prices"]
근거:
  - "./dev build/abacus -f a.dat prices -X EUR → 줄마다 `1 EUR` 로 환산되고 `<Adjustment>`/`<Revalued>` 줄이 끼어든다 (이전 세션 기록)"
  - "./dev build/abacus -f chain.dat -Q --price-exp 0 bal -X $ → stderr 에 상품마다 5번씩 `Warning: … failed` + `sh: 1: getquote: not found` (이전 세션 기록)"
  - "./dev build/abacus -f a.dat prices -b bogus → `While parsing option '-b'` 줄이 먼저 나온다 (이전 세션 기록)"
  - "D 지시문이 숫자만 있는 경우(`D 1.000,00`): 원본은 천 단위·소수점 쉼표 서식을 숫자만의 상품(null)에 옮긴다 (이전 세션 기록)"
  - "./dev build/abacus -f cd1.dat commodities (commodity DECL 선언만, P 줄에만 나온 PONLY) → 둘 다 안 나온다 (이전 세션 기록)"
기댄 것: ["spec/prices.md"]
주인: "늘한"
확정한 사람: ""
---

# 결정
- `prices -X/-V` 는 줄을 바꾸지 않는다 (원본은 환산하고 `<Adjustment>`/`<Revalued>` 줄이 끼어든다). `prices -V` 는 원본도 평소와 같다.
- `-Q --price-exp 0 bal -X` 에서 실패 경고의 줄 수는 맞추지 않는다 (환산 함수를 몇 번 부르느냐에 달려 있다. 처음 한 줄은 맞다).
- 시세 스크립트가 실제로 실행 가능한 파일이어도 아무것도 실행하지 않는다 (외부 명령 금지). 원본은 그것을 돌린다.
- `prices -b bogus` 의 `While parsing option '-b'` 줄은 짧은 옵션 이름으로만 재현한다 (`--begin` 으로 써도 `-b`).
- `D` 지시문이 숫자만인 경우, 자릿수만 옮기고 천 단위·쉼표 서식은 옮기지 않는다 (amount 파서에 해당 옵션이 없다).
- `commodities` 는 선언만 된 상품을 낸다. 원본은 `commodity DECL` 선언만 있거나 P 줄에만 나온 상품을 내지 않는다.

# 이유와 적용되는 곳
- 이유: 기록상 balance·commodity-pool 쪽 구현 범위 밖이라서. 외부 명령 실행은 금지.
- 적용: 위 옵션·지시어를 쓰는 장부. 쓰기 전에 원본으로 한 번 더 확인한다. 채점 여부는 [questions/O07-price-gaps.md](../questions/O07-price-gaps.md).
