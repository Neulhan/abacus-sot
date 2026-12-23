---
id: "D08"
kind: "decision"
status: "confirmed"
title: "없는 옵션과 음수 인자"
paths: ["accounts", "balance", "eval", "옵션 처리"]
evidence: ["src/option.cc:44", "src/option.cc:203", "src/option.cc:224"]
---

# D08 옵션 오류

**결정** `--tree` `--used` `--percentage` 는 이 원본에 없는 옵션이다. 만들지 않는다. 오류는 `Error: Illegal option --<이름>` (짧은 옵션은 `-<글자>`), 표준 오류, rc=1. 인자 `-5` 도 짧은 옵션으로 읽힌다. 있는 것: `accounts --flat`.

**확인**
```
abacus -f a.dat accounts --tree     -> Error: Illegal option --tree          rc=1
abacus -f a.dat accounts --used     -> Error: Illegal option --used          rc=1
abacus -f a.dat bal --percentage    -> Error: Illegal option --percentage    rc=1
abacus -f a.dat accounts --flat     -> a b                                   rc=0
abacus eval "-5"                    -> Error: Illegal option -5              rc=1
```
