---
id: D12
type: decision
status: confirmed
title: 기간 묶음은 구간 시작으로 나누고, 정렬은 상품이 다르면 상품 순서를 따른다
applies_to: [register, balance]
evidence:
  - "./dev abacus -f full.dat reg -M → 구간 `24-Jan-01 - 24-Jan-31`, `24-Feb-01 - 24-Feb-29`(윤년), 거래가 없는 달은 행 없음; 누계는 구간을 넘어 이어짐"
  - "./dev abacus -f full.dat reg -W → 첫 구간이 `23-Dec-31 - 24-Jan-06` (월요일 시작, 거래 날짜 앞으로 확장)"
  - "./dev abacus -f full.dat reg -Y → `24-Jan-01 - 24-Dec-31` 한 구간, 같은 계정이 상품별 합산되어 한 행"
  - "./dev abacus -f full.dat reg -D → 구간 `24-Jan-01 - 24-Jan-01` (시작=끝도 범위로 찍힘)"
  - "./dev abacus -f full.dat reg --dow → 묶음 이름 `Mondays`(1/1·1/15 합침), `Tuesdays`(3/5), `Saturdays`(2/10) 가 요일 순서로 나오고, 행의 날짜 열에는 묶음의 첫 날짜(24-Jan-01, 24-Mar-05, 24-Feb-10)가 찍힘"
  - "./dev abacus -f full.dat reg --sort -amount → EUR 행이 먼저, 그 뒤 `$` 행이 큰 순 (금액 정렬은 상품이 다르면 상품 비교로 갈림; src/value.cc:1148 compare_by_commodity)"
  - "./dev abacus -f full.dat reg -p 2024/02 -M → 2월 구간 하나만"
checks: [reg-monthly, reg-weekly, reg-yearly, reg-dow, reg-sort-amount, reg-now-month]
---

# 결정
- 기간 보고서에서 한 거래가 어느 구간인지는 시작이 아니라 `end_of_duration` 기준으로 판단한다 (기준 세션이 `finish` 로 해서 합계가 틀렸다 → 수정).
- 금액 정렬: 상품이 같으면 수치, 다르면 `compare_by_commodity`. 오류로 처리하지 않는다.
- `--dow` 는 날짜가 아니라 요일로 묶고 요일 순으로 낸다 (위 evidence).
