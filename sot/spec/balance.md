---
id: "S-balance"
종류: "스펙"
상태: "확정"
title: "balance (와 cleared)"
applies_to: ["balance", "cleared"]
checks: ["bal-empty-zero", "bal-flat", "bal-lots", "bal-value-latest-price", "bal-x-eur", "bal-percent-multi", "bal-percent-short", "bal-pivot-payee", "bal-sort-amount", "bal-cleared", "query-dollar-escape", "query-paren-missing"]
근거:
  - "src/report.cc:2217-2224 — balance 의 amount 너비 20"
  - "./dev (이전 세션 기록) abacus -f full.dat bal -V → Equity:Open 이 `$-1,575.000` (= EUR -500 × 1.15; 3/5 거래의 `@ $1.15`)"
  - "./dev (이전 세션 기록) abacus -f full.dat bal -X EUR → 모든 `$` 가 EUR 로 (`EUR 630.43` …, 소수 2자리), 합계 `EUR -695.65`, 천 단위 구분 없음"
  - "./dev (이전 세션 기록) abacus -f full.dat bal --lots → 비용 표기 `EUR -100.00 {$1.150} [2024/03/05]` 가 별도 행으로 갈라짐"
  - "./dev build/abacus -f full.dat bal -E → 0 금액 계정이 `$0.000` (재실행 첫 줄까지 확인)"
  - "./dev (이전 세션 기록) bal --percent 에서 여러 상품이면 `Cannot convert a balance with multiple commodities to an amount` (비교 항목 bal-percent-multi)"
  - "./dev (이전 세션 기록) abacus -f full.dat cleared → 3열 레이아웃(누계·청산액·날짜·계정)"
  - "./dev (이전 세션 기록) abacus -f full.dat budget → 출력 없음, 코드 0 (예산 거래가 없어서인지 확인 안 함)"
기댄 것: ["facts/precision.md", "facts/zero-hidden.md"]
---

# 출력
- 합계줄 구분선은 항상 `-` 20 개. 금액 열 너비 20, 계정은 들여쓰기로 트리를 보인다.
- 금액 자릿수와 0 처리는 [facts/precision.md](../facts/precision.md), 0 행 숨김은 [facts/zero-hidden.md](../facts/zero-hidden.md).

# 옵션
- `-V`: 보고 시점에 **가장 늦은 날짜**의 가격으로 환산한다. 거래의 `@` 가격도 가격 기록으로 쓰인다 ([spec/prices.md](prices.md)).
- `-X 상품`: 모든 금액을 그 상품으로 환산. 출력 자릿수는 그 상품의 정밀도. 가격 사슬(`EUR → $`, `EUR → GBP`)은 `pricemap` 이 보여 주는 그래프로 찾는다.
- `--lots`: 비용 표기 금액이 별도 행으로 갈라진다.
- `--percent` 는 **존재하는** 옵션이다 (`--percentage` 는 없음).
- `-E`: 0 금액 행도 보인다.
- 패턴 인자는 [facts/query-dollar.md](../facts/query-dollar.md).
- `cleared`, `budget`: 한 번씩만 돌려 봤다 ([questions/O03-unprobed-commands.md](../questions/O03-unprobed-commands.md)).
