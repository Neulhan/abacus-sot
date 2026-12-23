---
id: D02
type: decision
status: confirmed
title: 저널을 먼저 읽고 그 뒤에 명령을 찾는다 (전위 명령은 저널을 안 읽는다)
applies_to: [common, cli]
evidence:
  - "src/global.cc:235-250 — read_journal_files() 뒤에야 look_for_command, 실패 시 `Unrecognized command`"
  - "src/session.cc:97 — 저널 없음 오류"
  - "./dev env -u ABACUS abacus --args-only bogus → stderr `Error: No journal file was specified (please use -f)`, 코드 1 (Unrecognized 가 아님)"
  - "./dev abacus -f a.dat bogus → `Error: Unrecognized command 'bogus'`, 코드 1; 장부에 파싱 오류가 있으면 그 오류가 먼저 나오고 Unrecognized 는 나오지 않는다"
  - "./dev abacus eval '1 + 2' (-f 없음) → 3, 코드 0 — eval 은 저널 불필요"
checks: [nojournal-badverb, precmd-no-journal-read, cmd-period, cmd-format-precmd]
---

# 결정
순서: 옵션 처리 → (전위 명령이면 바로 실행) → 저널 읽기(오류 누적) → 명령 찾기 → 실행.
전위 명령: `args eval expr format generate parse period query script source template` (`src/report.cc:2318-2360`). 이들은 저널 없이 돈다.
나머지 명령(`echo` 포함)은 저널이 필요하다.
