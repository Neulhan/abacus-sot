---
id: "O1"
kind: "open"
status: "open"
title: "found-noargs 는 맞출 수 없을 가능성이 크다"
paths: ["인자 없이 실행"]
evidence: ["compare/cases/found-noargs/cmd", "compare/cases/found-noargs/expected.code", "src/global.cc:416-419"]
---

# O1 인자 없는 실행

**아는 것** `found-noargs` 는 `"$ABACUS"` 만 실행한다. 비교 스크립트는 환경 변수 `ABACUS` 를 **실행 파일 경로**로 둔다 (D01 에 따라 이것이 저널 파일이 된다). 기대값은 원본 실행 파일의 바이트를 장부로 읽다 난 오류 약 107 KB (`While parsing file "/work/build/abacus", line N:` …), 종료 코드 58, 표준 출력은 버전 안내 문단이다. Rust 실행 파일은 바이트가 달라 같은 출력이 될 수 없다.

환경 변수 없이 돌린 결과 (확인):
```
abacus                -> stdout: 버전 3줄(`Abacus 1.0.0-… the command-line accounting tool` …)
                         stderr: Error: No journal file was specified (please use -f)   rc=1
```

**모르는 것** 위 stdout 안내 문단을 어떤 조건에서 내는지(`--version` 과 같은 글인지) 소스로 확인하지 않았다.

**정해지기 전까지** 환경 변수 `ABACUS` 가 없을 때의 위 동작만 맞춘다. `found-noargs` 를 맞추려고 파서를 바이너리 쓰레기 입력에 맞게 손보지 않는다.
