---
id: "D05"
kind: "decision"
status: "confirmed"
title: "질의어 단어 맨 앞 백슬래시는 떼어진다"
paths: ["accounts 패턴", "balance·register 패턴"]
evidence: ["src/query.cc:357-360", "src/query.cc:100-120 (따옴표·정규식 안의 이스케이프는 별개)"]
---

# D05 질의어의 `\`

**결정** 단어(따옴표 밖) 맨 앞의 `\` 는 사라지고 다음 글자가 그 단어의 첫 글자가 된다. `\$` 는 `$` 와 같고, 정규식 `$` 는 모든 이름에 맞는다. 단어 가운데의 `\` 는 정규식에 그대로 간다.

**이유** `\$` 가 "문자 `$`" 라서 아무것도 안 맞는다고 짐작하기 쉽다. 반대다.

**확인** (계정 `a`, `b:c.d`, `Ab`)
```
abacus -f a.dat accounts '\$'     -> Ab a b:c.d   (전부)
abacus -f a.dat accounts 'a\$'    -> (아무것도 없음, rc=0)
abacus -f a.dat accounts 'a$'     -> a
abacus -f a.dat accounts 'b:c\.d' -> b:c.d
abacus -f a.dat accounts '\\'     -> Error: Incomplete escape sequence found.  The error occurred while parsing the regular expression: '\>>>HERE>>>'.   rc=1
```
`compare/cases/accounts-pat__` 기대값(`accounts '\$'` → 계정 전부)과 일치.
