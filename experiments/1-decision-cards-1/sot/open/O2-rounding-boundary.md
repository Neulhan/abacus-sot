---
id: "O2"
kind: "open"
status: "open"
title: "x.xx5 경계 반올림과 <Adjustment> 행"
paths: ["register -X", "balance -X", "-V"]
evidence: ["compare/cases/register-multi_28", "src/filters.cc:770-880"]
---

# O2 경계값 반올림

**아는 것** `-X EUR` 로 환산한 register 는 `<Revalued>`, `<Adjustment>` 행을 만든다 (`register-multi_28` 기대값). 거래 안에서 반올림한 표시 값의 합이 0 이 아닐 때 생기는 것으로 보인다.

환산 결과가 정확히 `x.xx5` 일 때의 표시값 (`P 2024/01/01 EUR $2.00`, `abacus reg -X EUR` 로 `$0.01 … $0.07` 포스팅):
```
$0.01/2 = 0.005 -> 숨겨짐(0)     $0.03/2 = 0.015 -> EUR 0.01
$0.05/2 = 0.025 -> EUR 0.02      $0.07/2 = 0.035 -> EUR 0.03
```
정확한 십진 반쪽이 모두 **0 쪽으로** 내려갔다. 이진 부동소수점 근사(0.025 는 위쪽 근사)를 따르는 규칙이었다면 0.025 는 0.03 이어야 하므로 그 가설과도 어긋난다.

**모르는 것** 위 규칙이 `<Adjustment>` 가 생기는 경우(`register-multi_28` 의 `EUR 0.01`, `EUR -0.01`)를 설명하는지, 곱셈·나눗셈 중간 결과의 반올림 시점이 어디인지.

**정해지기 전까지** 위 4개 관측과 `register-multi_28` 을 만족하는 반올림만 쓴다. 이 밖의 경계 사례는 원본으로 돌려 확인하고, 규칙을 일반화한 코드를 넣지 않는다.
