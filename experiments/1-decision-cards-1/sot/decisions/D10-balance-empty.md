---
id: "D10"
kind: "decision"
status: "confirmed"
title: "balance -E 는 0 계정을 보이고 방문한 통화로 0 을 찍는다"
paths: ["balance -E"]
evidence: ["src/report.cc:1040-1058"]
---

# D10 `balance -E`

**결정** `-E` 없으면 모든 금액이 0 인 계정은 줄도 합계도 없다. `-E` 는 그 계정을 트리로 보이고, 잎 계정은 그 계정이 방문한 통화의 0 (`$0.00`), 합산 줄은 통화 없는 `0` 이다.

**확인** (`z.dat`: Assets:Cash `$0.00` / Assets:Bank `$0.00` 거래 하나)
```
abacus -f z.dat bal      -> (출력 없음) rc=0
abacus -f z.dat bal -E   ->                    0  Assets
                                           $0.00    Bank
                                           $0.00    Cash
                            --------------------
                                                0
```
