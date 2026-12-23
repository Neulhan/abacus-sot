---
id: "S-cli"
종류: "스펙"
상태: "확정"
title: "진입점·옵션·환경 변수·REPL"
applies_to: ["cli", "common"]
checks: ["repl-session", "nojournal-nocmd", "nojournal-badverb", "precmd-no-journal-read", "cmd-period", "cmd-format-precmd", "env-abacus-file", "env-abacus-vs-f", "env-file-beats-abacus", "env-columns", "bogus-option", "accounts-option-illegal", "python-option", "python-command", "init-file-missing"]
근거:
  - "src/global.cc:235-250 — read_journal_files() 뒤에야 look_for_command, 실패 시 `Unrecognized command`"
  - "src/session.cc:97 — 저널 없음 오류"
  - "src/report.cc:2318-2360 — 전위 명령 목록"
  - "src/main.cc:104-130 — 명령이 없으면 REPL 분기"
  - "src/main.cc:107-120 — script_ 모드 `while (status == 0 && !in.eof())`"
  - "src/global.cc:416-419 — ABACUS_FILE 이 없을 때만 ABACUS 를 `--file` 로 처리"
  - "./dev env -u ABACUS build/abacus bogus → stderr `Error: No journal file was specified (please use -f)`, 코드 1 (이번 세션 재실행)"
  - "./dev env -u ABACUS build/abacus eval '1 + 2' → `3`, 코드 0 (재실행)"
  - "./dev build/abacus -f full.dat --python bal → `Error: Illegal option --python`, 코드 1; `accounts --tree` → `Error: Illegal option --tree` (재실행)"
  - "./dev build/abacus -f full.dat --init-file nothere bal → `Exception during initialization: Could not find specified init file \"nothere\"`, 코드 1 (재실행)"
  - "./dev build/abacus --help → stderr `execlp: man: No such file or directory`, 코드 0 (재실행)"
  - "./dev (이전 세션 기록) printf 'bal\\nbogus\\nquit\\n' | abacus -f ok.dat → stdout 에 버전 3줄 + 잔액표, stderr 에 `Error: Unrecognized command 'bogus'`, 코드 0"
  - "./dev (이전 세션 기록) env ABACUS=ok.dat abacus -f a.dat bal → a.dat 만; env ABACUS_FILE=ok.dat ABACUS=a.dat abacus bal → ok.dat; env ABACUS_FILE=ok.dat abacus -f a.dat -f ok.dat bal → 합산; env ABACUS=ok.dat abacus --args-only bal → 저널 없음 오류, 코드 1"
  - "./dev (이전 세션 기록) abacus -f - -f - bal < a.dat → 표준 입력은 한 번만 읽힘"
기댄 것: []
---

# 처리 순서
옵션 처리 → 전위 명령이면 바로 실행 → 저널 읽기(오류는 쌓아 둠) → 명령 찾기 → 실행.
- 전위 명령(저널을 안 읽음): `args eval expr format generate parse period query script source template`. 나머지는 `echo` 포함 모두 저널이 필요하다.
- 저널이 없으면 모르는 명령이어도 `Error: No journal file was specified (please use -f)`, 코드 1.
- 저널에 파싱 오류가 있으면 그 오류가 나오고 `Unrecognized command` 는 나오지 않는다.
- 모르는 명령(저널은 있음): `Error: Unrecognized command 'x'`, 코드 1. 일반 예외 하나의 종료 코드는 1 (여러 오류는 [facts/error-count-exit.md](../facts/error-count-exit.md)).

# 저널 지정
- 환경 변수 `ABACUS_FILE` 이 없으면 `ABACUS` 가 첫 저널 파일이다. 둘 다 있으면 `ABACUS_FILE` 이 이긴다.
- 명령줄의 첫 `-f` 는 환경에서 온 파일을 비우고 대체한다. 두 번째 `-f` 부터는 추가한다.
- `--args-only` 는 환경 변수와 초기화 파일을 모두 무시한다.
- `-f -` 는 표준 입력이며 여러 번 써도 한 번만 읽는다.
- `~/.abacusrc` 와 `ABACUS_INIT` 의 `--file ...` 줄이 옵션으로 읽힌다 (비교 항목 없음).
- `COLUMNS=40` 은 register 열 너비에 반영된다.

# 명령이 없을 때 (REPL)
- 명령이 없으면 오류가 아니라 버전 배너 3줄(stdout)을 찍고 stdin 에서 한 줄씩 명령을 읽는다. 줄의 오류는 stderr 에 내고 계속한다. `quit` 또는 EOF 에서 종료 코드 0.
- stdin 이 터미널이 아니면 프롬프트 글자는 없다.
- 저널이 없으면 배너를 찍은 뒤 `Error: No journal file was specified (please use -f)` 와 코드 1 이 **같이** 나온다 (`nojournal-nocmd`).

# 거절하는 옵션·명령
- 없는 옵션(`--python`, `--import`, `--bogusopt`, `--tree`, `--used`, `--width`): `Error: Illegal option --이름`, 코드 1. 옵션이 있는지 의심되면 먼저 원본에서 이 오류가 나는지 돌려 본다. 옵션 목록의 기준은 `src/*.cc` 의 `OPT(...)`.
- 없는 명령(`python`): `Error: Unrecognized command 'python'`, 코드 1.
- `--init-file 없는파일`: `Exception during initialization: Could not find specified init file "…"` (`Error:` 접두 없음), 코드 1.
- `--version`: 배너 3줄이며 `… without support for gpg encrypted journals and without Python support` 를 포함, 코드 0.

# 스크립트·도움말·로그
- `--script <존재하는 파일>`: 줄마다 명령을 실행하고 `#` 줄과 빈 줄은 건너뛴다 (`src/main.cc:113-120`).
- `--script <없는 파일>`: 원본은 끝나지 않는다 (10초 제한에서 코드 124). 이식에서 하기로 한 것은 [decisions/D02-script-missing.md](../decisions/D02-script-missing.md).
- `--help`: 원본은 `man 1 abacus` 를 실행한다. 이 컨테이너엔 man 이 없어 위 stderr 한 줄, 코드 0.
- `-v`: stderr 에 `    2ms  [INFO]  Abacus starting` 같은 경과 시간 로그 5줄. `--debug x` 는 로그 없음.
