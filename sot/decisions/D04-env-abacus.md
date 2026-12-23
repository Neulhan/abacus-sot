---
id: D04
type: decision
status: confirmed
title: 환경 변수 ABACUS 는 저널 파일이다 — 채점 환경에서는 늘 켜져 있다
applies_to: [common, env, cli]
evidence:
  - "src/global.cc:416-419 — ABACUS_FILE 이 없을 때만 ABACUS 를 `--file` 로 처리 (폐기 예정 호환 코드)"
  - "./dev env ABACUS=ok.dat abacus bal → ok.dat 의 잔액표"
  - "./dev env ABACUS=ok.dat abacus -f a.dat bal → a.dat 만 읽음 (첫 -f 가 환경에서 온 파일을 비움)"
  - "./dev env ABACUS_FILE=ok.dat ABACUS=a.dat abacus bal → ok.dat (ABACUS_FILE 우선)"
  - "./dev env ABACUS_FILE=ok.dat abacus -f a.dat -f ok.dat bal → a.dat+ok.dat 합산 (두 번째 -f 부터는 추가)"
  - "./dev env ABACUS=ok.dat abacus --args-only bal → `No journal file was specified`, 코드 1 (--args-only 는 환경 변수를 무시)"
  - "compare/run.sh:41 — 모든 항목에 ABACUS=<실행 파일 경로> 를 넣어 돌린다"
  - "compare/cases/found-noargs — expected.err 가 `While parsing file \"/work/build/abacus\"` 로 시작하는 ELF 파싱 오류 수십 줄 (종료 코드 58)"
  - "./dev abacus -f - -f - bal < a.dat → 표준 입력은 한 번만 읽힌다 (출력이 -f - 한 번일 때와 같음)"
checks: [env-abacus-file, env-abacus-vs-f, env-file-beats-abacus, env-columns]
---

# 결정
1. `ABACUS`(=ABACUS_FILE 이 없을 때) → 첫 저널 파일. 명령줄의 첫 `-f` 는 그것을 대체하고, 이후 `-f` 는 추가한다. `--args-only` 면 환경·초기화 파일을 모두 무시한다.
2. 채점 환경에서 `-f` 도 `--args-only` 도 없는 항목은 **Rust 실행 파일 자신을 저널로 읽는다.** 그 stderr 에는 실행 파일 경로와 바이너리 쓰레기가 들어가므로 원본과 같은 바이트가 나올 수 없다. `found-noargs` 는 **맞추지 않는 항목**이다 (기준 세션도 이것 하나만 못 맞췄다). 이 항목에 시간을 쓰지 않는다.
3. 같은 이유로 새 비교 항목을 만들 때는 `-f` 를 주거나 `env -u ABACUS` 를 쓴다.

# 같이 확인된 것
- `COLUMNS=40` 이 register 열 너비에 반영된다 (`env-columns`).
- `~/.abacusrc` (HOME) 와 `ABACUS_INIT` 의 `--file ...` 줄이 옵션으로 읽힌다 (./dev 로 확인, 항목 없음 → [O03](../open/O03-unprobed-commands.md)).
