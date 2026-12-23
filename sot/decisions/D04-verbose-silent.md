---
id: "D04"
종류: "결정"
상태: "확인 전"
title: "-v/--verbose/--debug/--trace/--verify* 는 인자만 소비하고 로그를 내지 않는다"
applies_to: ["cli"]
checks: []
근거:
  - "./dev (이전 세션 기록) abacus -f ok.dat -v bal → stderr 에 `    2ms  [INFO]  Abacus starting` 등 경과 시간이 든 로그 5줄"
  - "./dev (이전 세션 기록) abacus -f ok.dat --debug x bal → 일반 보고서와 같고 로그 없음"
기댄 것: ["spec/cli.md"]
주인: "늘한"
확정한 사람: ""
---

# 결정
이 옵션들은 인자만 소비하고 로그를 내지 않는다.

# 이유와 적용되는 곳
- 이유: 경과 시간(ms)이 든 로그는 같은 바이트가 나올 수 없다. `--trace`·`--verify` 는 돌려 보지 않았다.
- 적용: `-v`, `--verbose`, `--debug`, `--trace`, `--verify*`. 채점이 이를 비교하는지는 [questions/O05-script-help-verbose.md](../questions/O05-script-help-verbose.md).
