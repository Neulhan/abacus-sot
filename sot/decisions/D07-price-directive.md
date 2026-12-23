---
id: D07
type: decision
status: confirmed
title: P 지시문은 심볼을 읽고 남은 문자열에서 가격을 읽는다; @ 가격도 가격 기록이 된다
applies_to: [parser, prices, pricedb, balance]
evidence:
  - "src/textual_directives.cc:167 — `Pricing entry failed to parse`"
  - "./dev abacus -f pextra.dat prices (`P 2024/01/01 EUR $1.10 extra`) → `2024/01/01 EUR             $1.10`, 코드 0 (뒤 글자는 무시)"
  - "./dev abacus -f pbad.dat prices (줄 3 `P bad`) → stderr `While parsing file \"…\", line 3:\\nError: Pricing entry failed to parse`, 코드 1"
  - "./dev abacus -f full.dat pricedb → 4줄: P 3개 + 거래 `@ $1.15`(2024/03/05) 1개. 가격 단위 상품($ → GBP)별로 묶여 `P 2024/03/01 00:00:00 EUR GBP1.30` 이 마지막이고 날짜순이 아니다"
  - "./dev abacus -f full.dat prices → `2024/03/05 EUR            $1.150` (소수 3자리 — D08), 마지막 줄 `2024/03/01 EUR           GBP1.30`"
checks: [price-directive-trailing, price-directive-bad, cmd-prices, cmd-pricedb, cmd-pricemap]
---

# 결정
- `P 날짜 심볼 가격` 에서 심볼을 먼저 떼고 나머지를 금액으로 읽는다. 줄 전체에서 금액을 찾지 않는다.
- 거래의 `@`/`@@` 가격은 해당 거래 날짜의 가격 기록이 된다 (`prices`, `pricedb`, `-V` 에 영향).
- `prices` 줄의 금액은 공백 맞춤된 열이다 (`EUR` 뒤 공백 수는 `cmd-prices` 로 확인).
