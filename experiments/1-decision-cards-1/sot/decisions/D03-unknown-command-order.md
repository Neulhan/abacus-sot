---
id: "D03"
kind: "decision"
status: "confirmed"
title: "알 수 없는 명령은 저널을 읽은 뒤에 거부된다"
paths: ["알 수 없는 명령"]
evidence: ["src/global.cc:228-251"]
---

# D03 알 수 없는 명령의 순서

**결정** 선행 명령(`eval` 등 저널이 필요 없는 것)이 아니면 먼저 저널을 읽는다. `Unrecognized command` 는 그 뒤에 나온다. 그래서 저널이 없거나 깨져 있으면 그 오류가 먼저 나오고 명령 이름은 검사되지 않는다.

**확인**
```
abacus -f a.dat foo          -> Error: Unrecognized command 'foo'                 rc=1
abacus -f nonexist.dat foo   -> Error: Cannot read journal file "/tmp/nonexist.dat"   rc=1
abacus -f e3.dat foo         -> D02 와 같은 파싱 오류, rc=2
abacus --zzz -f a.dat accounts -> Error: Illegal option --zzz                       rc=1
```
