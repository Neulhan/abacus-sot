---
id: D15
type: decision
status: confirmed
title: prices 계열의 줄 순서·가격 표기·pricemap 번호·-Q 의 stderr
applies_to: [prices, pricedb, pricemap, balance, register]
evidence:
  - "./dev build/abacus -f a.dat prices (P 5개 + `@ $1.15` 1개: EUR→$ 3건, BTC→EUR, EUR→GBP, GBP→$) → EUR/$ 3줄이 날짜가 섞여도 한 묶음으로 먼저 나오고(1/01, 1/10, 2/01), 그 뒤 BTC(1/05), EUR/GBP(3/01), GBP/$(3/02). 묶음 = (상품, 가격 상품) 쌍, 묶음 순서 = 첫 가격 날짜(같으면 상품 기호순)"
  - "./dev build/abacus -f a.dat prices → `2024/03/01 EUR           GBP0.85` (P 줄의 `GBP 0.85` 가 접두·붙여쓰기로 찍힌다: P 줄의 금액은 상품 서식을 배우지 않는다)"
  - "./dev build/abacus -f a.dat pricedb --both-directions → 거꾸로 적힌 가격도 뒤집어 같이 나온다 (`P … $ 0.91 EUR`, `P … EUR BTC0`); 뒤집은 값은 P 줄에 적힌 자릿수를 그대로 쓴다"
  - "./dev build/abacus -f a.dat pricemap → 정점 번호가 5 부터 (`5[label=\"$\"]`): 내장 상품 5개가 앞에 있고 이후는 장부에서 처음 만들어진 순서 (P 줄은 가격의 상품이 먼저 만들어진다). 간선은 가격이 처음 기록된 순서, 왼쪽이 가격이 붙은 상품·오른쪽이 가격의 상품 (`6--5` = EUR--$)"
  - "./dev build/abacus -f a.dat prices --sort amount → `$` 금액 4줄(오름차순), `30000 EUR`, `GBP0.85`: 다른 상품의 금액은 상품 기호순으로 먼저 가른다"
  - "./dev build/abacus -f a.dat prices -s → 계정(=상품)별 합계, 날짜는 전체에서 가장 이른 날짜(`2024/01/01 BTC …` 인데 BTC 가격은 1/05)"
  - "./dev build/abacus -f a.dat -Q prices → stderr `sh: 1: getquote: not found` 한 줄, stdout 은 그대로. `--getquote /bin/nonexist` 면 `sh: 1: /bin/nonexist: not found`, 실행 권한이 없는 파일이면 `Permission denied`"
checks: [prices-basic, prices-latest, prices-monthly, prices-sort-amount, prices-subtotal, pricemap-basic, pricemap-chain, prices-download, prices-getquote-missing]
---

# 결정
- 위 순서·표기를 그대로 따른다. `-Q`/`--download` 는 원본이 시세 스크립트를 셸로 띄워 실패하는 글자만 재현한다 (스크립트를 실제로 실행하지 않는다). 대상 상품 묶음 하나당 한 줄; 값 환산(`-V`/`-X`) 중에 상품마다 다시 시도할 때는 줄 앞에 `Warning: Price quote script failed for commodity 'X'` 가 붙는다.
- 0 금액 가격(`P … EUR $0`)은 `--empty` 없이는 줄이 숨는다 (D10).
