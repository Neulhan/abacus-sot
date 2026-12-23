---
id: sot-readme
type: index
title: abacus Rust 포팅 SoT — 첫 장
---

# 먼저 읽을 것

원본 = `build/abacus` (C++). 목표: 전체 명령(Python·GPG 제외)을 `rust/` 에서 같은 stdout·stderr·종료 코드로. 근거는 `src/`, `doc/`, `./dev build/abacus ...` 실행뿐.

## 규칙 (모든 카드 공통)
- 바이트 단위 비교다. 비교는 `compare/run.sh` 형식이고 **채점 환경 변수 `ABACUS`=실행 파일 경로**가 늘 켜져 있다 → `-f` 없는 항목은 실행 파일을 장부로 읽는다 ([D04](decisions/D04-env-abacus.md)).
- 원본 실행은 `./dev bash ...` (저장소가 `/work`). 카드에 없는 동작은 코드·원본 실행으로 알 수 있는 것이다.

## 파일
[map.md](map.md) 지도 · [checks.md](checks.md) 검증 기준·실행법 · `decisions/` 확정 · `open/` 열림(허용 범위 적힘) · `cases/` 비교 항목 78개(구간 밖 포함, 원본에서 생성) · [DROPPED.md](DROPPED.md)

## 카드 색인
| id | 한 줄 |
|---|---|
| D01 | 명령이 없으면 REPL 로 들어간다 |
| D02 | 저널을 먼저 읽고, 그 뒤에 명령을 찾는다 |
| D03 | 종료 코드 = 오류 수, 출력 없음 |
| D04 | `ABACUS` 환경 변수 = 저널, `-f` 는 이를 비운다 |
| D05 | `eval` 의 평가 순서와 출력 모양 |
| D06 | 질의어 `\$` 는 `$` 로 읽힌다 |
| D07 | `P` 지시문 파싱 |
| D08 | 금액 자릿수는 상품별 최대 정밀도 |
| D09 | `-V`/`-X` 는 가장 늦은 가격을 쓴다 |
| D10 | 0 금액 행은 `--empty` 없이 숨는다 |
| D11 | register 계정 이름은 열 너비에 맞춰 줄인다 |
| D12 | 기간 묶음·정렬 규칙 |
| D13 | 오류 문맥 줄 순서 |
| D14 | 범위 밖 옵션은 `Illegal option` |
| O01 | `generate` 난수 |
| O02 | 주소가 찍히는 디버그 출력 |
| O03 | 아직 깊게 안 본 명령 |
| O04 | 0.005 경계 반올림 |
| O05 | `--script`, `--help`, `-v` |
