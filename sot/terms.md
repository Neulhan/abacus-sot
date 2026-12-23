---
id: "T-terms"
종류: "용어"
상태: "확정"
title: "헷갈리기 쉬운 말"
applies_to: ["common"]
checks: []
근거:
  - "src/report.cc:2318-2360 — 전위 명령 목록"
  - "compare/run.sh, sot/cases/regen.sh — 비교 항목의 구성"
기댄 것: []
---

| 말 | 뜻 |
|---|---|
| 저널 | 장부 파일. `-f`, 환경 변수 `ABACUS`/`ABACUS_FILE` 로 지정한다 ([spec/cli.md](spec/cli.md)). |
| 전위 명령 | 저널을 읽기 전에 실행되는 명령: `args eval expr format generate parse period query script source template`. `echo` 는 아니다. |
| 환경 변수 `ABACUS` | 원본 실행 파일 경로가 아니라 **저널 파일**이다. 채점에서는 늘 켜져 있고 실행 파일 경로가 들어 있다 ([rules/compare.md](rules/compare.md)). |
| 상품 | `$`, `EUR`, `GBP` 같은 금액 단위. 정밀도·기호 위치·구분 문자가 상품마다 하나씩이다 ([facts/precision.md](facts/precision.md)). |
| 거래 / 게시물 | 거래(xact)는 날짜·수취인 한 건, 게시물(post)은 그 안의 계정·금액 줄 하나. |
| 수취인 | 거래 첫 줄의 이름. `;` 이하까지 포함될 수 있다 ([facts/journal-syntax.md](facts/journal-syntax.md)). |
| 가격 기록 | `P` 지시문 또는 거래의 `@`/`@@` 가 만드는 (날짜, 상품, 가격) 한 건. |
| 묶음 (prices) | (상품, 가격 상품) 쌍. `prices` 줄은 묶음 단위로 나온다 ([spec/prices.md](spec/prices.md)). |
| 구간 (register) | `-M`, `-W`, `-Y`, `-D` 가 만드는 기간 한 칸 ([spec/register.md](spec/register.md)). |
| 비교 항목 | 폴더 하나 = 명령 + 입력 + 원본이 낸 `expected.out/err/code`. `compare/cases`(원본 쪽 항목)와 `sot/cases`(참가자 항목)가 있다. |
| 원본 | `build/abacus` (C++). `./dev` 가 채점과 같은 컨테이너에서 실행한다. |
