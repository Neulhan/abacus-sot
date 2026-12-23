---
id: D01
type: decision
status: confirmed
title: 명령이 없으면 REPL 로 들어간다
applies_to: [common, cli]
evidence:
  - "src/main.cc:104-130 — script_ 가 없고 남은 인자가 비면 REPL 분기(show_version_info 후 stdin 명령 루프)"
  - "./dev: printf 'bal\\nbogus\\nquit\\n' | abacus -f ok.dat → stdout 에 버전 3줄 + 잔액표, stderr 에 `Error: Unrecognized command 'bogus'`, 종료 코드 0"
  - "./dev: abacus -f a.dat (stdin 비어 있음) → 버전 3줄, 종료 코드 0"
checks: [repl-session, nojournal-nocmd]
---

# 결정
`-f` 가 있고 명령이 없으면 오류가 아니라 **버전 배너(stdout)를 찍고 stdin 에서 한 줄씩 명령을 읽는다.** 줄의 오류는 stderr 에 내고 계속한다. `quit` 또는 EOF 에서 종료 코드 0.

# 이상해 보이는 점
- 저널이 없으면(`-f` 도 환경 변수도 없음) 배너를 찍은 뒤 `Error: No journal file was specified (please use -f)` 와 종료 코드 1 이 **같이** 나온다 (`nojournal-nocmd`).
- stdin 이 터미널이 아니면 프롬프트 글자는 나오지 않는다.
