---
id: "D01"
kind: "decision"
status: "confirmed"
title: "환경 변수 ABACUS 는 첫 -f 에 지워진다"
paths: ["accounts", "balance", "register", "-f", "환경 변수"]
evidence: ["src/global.cc:416-419", "src/session.h:213-222"]
---

# D01 환경 변수 `ABACUS`

**결정** `ABACUS` 환경 변수는 `-f` 와 같은 저널 파일 지정이다. 명령줄에 `-f` 가 하나라도 있으면 환경에서 온 파일은 버려지고(첫 `-f` 에서만), `-f` 가 없으면 그 파일을 읽는다. `ABACUS_FILE` 이 있으면 `ABACUS` 는 무시된다.

**이유** `-f` 와 합쳐 읽는다고 짐작하기 쉽다. 아니다.

**확인** (`a.dat` = a 계정, `b.dat` = c 계정 거래 하나씩)
```
ABACUS=a.dat abacus -f b.dat accounts            -> c d
ABACUS=a.dat abacus accounts                     -> a b
ABACUS=a.dat abacus -f b.dat -f a.dat accounts   -> a b c d
ABACUS_FILE=b.dat ABACUS=a.dat abacus accounts   -> c d
```
`-f` 가 둘 이상이면 이어서 누적한다. 파일 없고 환경도 없으면 `$HOME/.abacus` 를 읽고, 그것도 없으면 `Error: No journal file was specified (please use -f)` (`src/session.cc:90-98`).
