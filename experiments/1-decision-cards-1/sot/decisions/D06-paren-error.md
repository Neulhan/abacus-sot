---
id: "D06"
kind: "decision"
status: "confirmed"
title: "질의어 괄호 오류 글자"
paths: ["accounts 패턴", "balance·register 패턴"]
evidence: ["src/query.cc:372-374", "compare/cases/accounts-badpat/cmd"]
---

# D06 닫히지 않은 괄호

**결정** 질의어의 열린 괄호 오류는 문맥 줄 없이 한 줄이다.

**확인**
```
abacus -f a.dat accounts "(unclosed"   -> Error: Missing ')'      rc=1   (표준 출력 없음)
```
