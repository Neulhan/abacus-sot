---
id: "sot-readme"
title: "abacus Rust 포팅 SoT — 첫 장"
---

sot/의 내용이 원본을 돌린 결과와 다르면 원본을 따르고, 어긋난 곳을 보고한다. 원본과 다르게 하기로 했다고 적힌 항목만 예외다.

원본 = `build/abacus` (C++), 실행은 `./dev`. 채점 환경에는 환경 변수 `ABACUS`(=저널 파일)가 늘 켜져 있다.

# 어디에 무엇이
- `spec/` 명령별 스펙 (옮길 때 그 파일만 읽는다): cli, eval, balance, register, print, prices, generate, stats, select, equity, xact, convert, accounts
- `rules/compare.md` 같다고 보는 기준, 실행법
- `facts/` 여러 명령에 걸친 사실: precision, zero-hidden, error-context, error-count-exit, query-dollar, journal-syntax
- `decisions/` 결정 D01–D10 · `questions/` 질문 O01–O07
- `terms.md` 용어 · `sources.md` 근거 위치와 모듈↔Rust 파일 표 · `cases/` 비교 항목 78개

# 아직 안 옮긴 명령 (스펙 없음, 이 순서로)
1. 스펙 있는 명령: cli → eval → balance → register → print → prices → accounts → stats → generate
2. 스펙이 얇은 명령: select, equity, xact, convert (O03)
3. 스펙 없음: `payees` `commodities` `tags` (비교 항목 `cmd-*` 만), `csv` `draft` `budget` `emacs` `lisp` `xml` `cleared` `reload` `source` `script` `template` `args` `parse` `query` `format` `period` `echo` (O02, O03)

# 사람의 확인을 기다림 (늘한)
- 결정: D01 found-noargs 제외 · D02 없는 --script 즉시 종료 · D03 --help man 흉내 · D04 -v 로그 없음 · D05 Python·GPG 제외 · D06 assert/check 이름 없는 식만 · D07 자동·주기 거래 일부 · D08 파서 미이식 목록 · D09 식 엔진 차이 · D10 prices 차이
- 질문: O02 주소 출력 · O03 안 본 명령 · O04 반올림 경계 · O05 script/help/-v · O06 식 엔진 채점 범위 · O07 prices 채점 범위 (O01 은 대체됨)
