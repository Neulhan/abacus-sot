---
id: "D04"
kind: "decision"
status: "confirmed"
title: "eval 이항 연산은 오른쪽 피연산자부터 평가한다"
paths: ["eval", "--limit 등 모든 식"]
evidence: ["src/op.cc:470-478 (한 식 안에서 left() 와 right() 를 호출. 원본 빌드는 오른쪽을 먼저 평가함)"]
---

# D04 이항 연산 평가 순서

**결정** 두 쪽이 모두 오류(알 수 없는 식별자 등)일 때 오른쪽 오류가 보고된다. 오른쪽을 먼저 계산한다.

**이유** 왼쪽부터라고 짐작하기 쉽다.

**확인**
```
abacus eval "abc + def"   -> While evaluating value expression:
                               (abc + def)
                                      ^^^
                             Error: Unknown identifier 'def'          rc=1
abacus eval "abc * def"   -> Error: Unknown identifier 'def'
abacus eval "1 + abc"     -> Error: Unknown identifier 'abc'
```
