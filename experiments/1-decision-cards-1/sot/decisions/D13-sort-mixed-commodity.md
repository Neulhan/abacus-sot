---
id: "D13"
kind: "decision"
status: "confirmed"
title: "통화가 다른 금액의 정렬은 통화 비교로 갈린다"
paths: ["register --sort", "balance --sort"]
evidence: ["src/value.cc:1140-1150", "src/commodity.h:293"]
---

# D13 통화가 다른 금액 비교

**결정** `--sort amount` 에서 두 금액의 통화가 다르면 오류가 아니라 `compare_by_commodity` 결과로 순서가 정해진다. 값 크기는 통화가 같을 때만 비교한다.

**확인** (`m.dat`: `$100.00` 급여, `5 EUR` 식비, `$-5.00` 은행 포스팅 등)
```
abacus -f m.dat reg --sort amount
  24-Jan-01 Pay | memo   Income:Salary   $-100.00   $-100.00
                         Assets:Bank      $100.00          0
  24-Jan-10 Buy          Assets:Bank       $-5.00     $-5.00
                         Expenses:Food      5 EUR     $-5.00
                                                       5 EUR          rc=0
```
(열 너비는 줄인 것. 같은 날 거래 안에서 `$` 가 `EUR` 앞에 놓인다. `--sort -amount` 는 날짜가 섞여 나온다 — 이 부분의 규칙은 확인하지 못했다.)
