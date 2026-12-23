---
title: "abacus SoT 첫 장"
kind: "readme"
method: "검증된 동작 명세"
---

# abacus 동작 명세 (SoT)

sot/의 내용이 원본을 돌린 결과와 다르면 원본을 따르고, 어긋난 곳을 보고한다. 원본과 다르게 하기로 했다고 적힌 항목만 예외다.

원본은 `./dev build/abacus`(컨테이너, 표준 입력을 비워 둔다)로 돌린다. 이 명세는 C++ 코드를 열지 않고 같은 동작을 구현하기 위한 것이다: 밖에서 보이는 출력·오류·종료 코드만 적었다. 조항 번호(`CLI-3` 등)마다 확인한 명령과 결과가 달려 있고, 확인하지 못한 것은 "미확인"이라 적었다.

## 어디에 무엇이 있나

| 파일 | 내용 |
|---|---|
| `map.md` | 원본 모듈 ↔ Rust 파일 ↔ 명세 ↔ 비교 항목 표 |
| `spec-cli.md` | 전역 옵션, `-f`, 환경 변수, 초기화 파일, 대화 모드, 종료 코드 |
| `spec-journal.md` | 장부 문법(거래·상태·코드·메모·보조 날짜·지시어·주석), 파싱 오류 |
| `spec-amount.md` | 금액·상품 서식·정밀 계산·가격(`P`, `@`, `-V`, `-X`, `-B`) |
| `spec-expr.md` | `eval` 식 평가 |
| `spec-time.md` | 날짜·`--now`·`TZ`·기간 식(`-p -b -e -M -W …`) |
| `spec-accounts.md` | `accounts` |
| `spec-balance.md` | `balance`/`bal` |
| `spec-register.md` | `register`/`reg` (열 너비, 약어, 구간 보고, 서식) |

## 읽는 순서
작업 하나에는 해당 명령 명세와 `spec-journal.md`, `spec-amount.md` 정도면 된다. 오류 글자와 종료 코드는 `spec-cli.md`(CLI-31~33)와 `spec-journal.md`(JNL-35) 에 있다.

## 범위
`compare/SLICE.md` 의 네 덩어리(공통 기반, `accounts`, `balance`, `register`). 범위 밖: Python 연동, GPG, 자동 거래(`=`)·정기 거래(`~`)·로트·`print`·`payees` 등 다른 명령.
