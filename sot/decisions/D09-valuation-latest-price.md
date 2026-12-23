---
id: D09
type: decision
status: confirmed
title: -V / -X 는 보고 시점에 가장 늦은 가격을 쓰고, 환산 경로는 풀 밖에서 곱한다
applies_to: [balance, register, prices]
evidence:
  - "./dev abacus -f full.dat bal -V → Equity:Open 이 `$-1,575.000` (= EUR -500 × 1.15; 가격 1.10(1/1)·1.20(3/1)이 아니라 3/5 거래의 `@ $1.15`)"
  - "./dev abacus -f full.dat bal -X EUR → 모든 `$` 가 EUR 로 (`EUR 630.43` …, 소수 2자리 = EUR 정밀도) 합계 `EUR -695.65`; 천 단위 구분 없음(`EUR -1369.57`)"
  - "./dev abacus -f full.dat reg -V → 행마다 누계가 환산값; 1/1 행의 EUR 500 은 `$550.000` (그날까지 가장 늦은 1.10)"
  - "./dev abacus -f full.dat bal --lots → 비용 표기 `EUR -100.00 {$1.150} [2024/03/05]` 가 별도 행으로 갈라짐"
checks: [bal-value-latest-price, bal-x-eur, bal-lots]
---

# 결정
- `bal -V` 는 마지막 가격(날짜 기준)으로, `reg -V` 는 각 행의 날짜까지의 가격으로 환산한다.
- 가격 사슬(`EUR → $`, `EUR → GBP`)은 `pricemap` 이 보여 주는 그래프로 찾는다 (`cmd-pricemap`).
- 구현 함정(기준 세션 기록): `-X` 에서 풀을 빌린 채 곱셈하면 `RefCell already borrowed`. 풀 조회와 곱셈을 분리한다.
