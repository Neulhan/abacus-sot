---
id: "O05"
종류: "질문"
상태: "확인 전"
title: "--script, --help, -v/--debug 를 채점이 비교하는가"
applies_to: ["cli"]
checks: []
근거:
  - "src/main.cc:107-120 — script_ 모드는 `while (status == 0 && !in.eof())` 로 줄을 읽는다"
  - "./dev build/abacus --help → stderr `execlp: man: No such file or directory`, 코드 0 (이번 세션 재실행)"
  - "./dev (이전 세션 기록) abacus -f ok.dat -v bal → 경과 시간(ms)이 든 `[INFO]` 로그 5줄"
기댄 것: ["spec/cli.md", "decisions/D02-script-missing.md", "decisions/D03-help-no-man.md", "decisions/D04-verbose-silent.md"]
주인: "늘한"
확정한 사람: ""
---

# 모르는 것
채점이 이 동작들을 비교하는지, 채점 환경에 `man` 이 있는지. 경과 시간 로그는 같은 바이트가 나올 수 없고 `--script` 의 없는 파일은 무한 루프라 비교할 수 없다.

# 정해지기 전까지 해도 되는 것
- `--script <존재하는 파일>` 은 소스대로 구현한다 ([spec/cli.md](../spec/cli.md)).
- `--help`, 없는 `--script`, `-v` 는 각각 D03, D02, D04 대로 한다. 구현 우선순위는 낮다.
- `-v` 의 `[INFO]` 줄을 내게 된다면 형식만 맞추고 시간 값은 맞추지 않는다.
