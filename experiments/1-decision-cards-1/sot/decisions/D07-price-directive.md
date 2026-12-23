---
id: "D07"
kind: "decision"
status: "confirmed"
title: "P 지시문 파싱 방식"
paths: ["P 지시문", "prices", "-V", "-X"]
evidence: ["src/pool.cc:516-545", "src/textual_directives.cc:165"]
---

# D07 `P` 지시문

**결정** 날짜(선택 시각) 필드를 떼고, **통화 심볼을 먼저 읽은 뒤 남은 글자에서 가격**을 읽는다. 줄 전체를 금액으로 읽지 않는다. 날짜가 숫자로 시작하지 않으면 날짜 없는 줄로 보고 시각은 실행 시점이다. 가격이 비면 `No quantity specified for amount`.

**확인** (뒤에 정상 거래 하나를 붙인 파일, `abacus -f p.dat prices`)
```
P 2024/01/15 EUR $1.10           -> 2024/01/15 EUR             $1.10
P 2024/01/15 12:00:00 EUR $1.10  -> 2024/01/15 EUR             $1.10   (시각은 prices 에 안 보임)
P 2024/01/15 EUR $1.10 ; c       -> 같음
P 2024/01/15 EUR 1.10            -> 2024/01/15 EUR               1.1
P 2024/01/15 "A B" $1            -> 2024/01/15 "A B"              $1
P 2024/01/15 EUR                 -> While parsing file "…/p.dat", line 1:
                                    Error: No quantity specified for amount   rc=1
P EUR $1.10                      -> 2026/12/23 EUR             $1.10   (실행한 날짜)
```
