---
id: "D11"
kind: "decision"
status: "confirmed"
title: "register 는 0 금액 행을 --empty 없이는 숨긴다"
paths: ["register"]
evidence: ["src/filters.cc:770-790 (output_rounding)", "src/filters.cc:874-876"]
---

# D11 register 의 0 행

**결정** 표시 금액이 0 인 포스팅은 `--empty` 가 없으면 출력하지 않는다. 판정은 **표시 정밀도로 반올림한 뒤**의 값이다. 거래의 모든 행이 숨겨지면 거래 줄도 없다. `--empty` 를 주면 0 은 통화 없이 `0` 으로 찍힌다.

**확인** (`z.dat` 은 D10 과 같다)
```
abacus -f z.dat reg           -> (출력 없음)
abacus -f z.dat reg --empty   -> 24-Jan-05 z                     Assets:Cash                       0            0
                                                                 Assets:Bank                       0            0
```
