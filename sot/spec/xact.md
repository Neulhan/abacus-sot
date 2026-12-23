---
id: "S-xact"
종류: "스펙"
상태: "확정"
title: "xact, draft"
applies_to: ["xact", "draft"]
checks: ["cmd-xact", "cmd-draft"]
근거:
  - "./dev (이전 세션 기록) abacus -f full.dat xact 2024/04/01 Test Assets:Bank:Checking 5 Expenses:Misc → 금액이 `$5.000`"
기댄 것: ["facts/precision.md"]
---

- 새 거래의 금액은 장부에서 배운 상품 정밀도로 찍힌다 (`5` → `$5.000`, [facts/precision.md](../facts/precision.md)).
- `draft` 의 내용은 비교 항목 `cmd-draft` 만 있고 따로 확인한 것이 없다 ([questions/O03-unprobed-commands.md](../questions/O03-unprobed-commands.md)).
- 날짜가 안 정해진 동안은 모든 낱말을 먼저 날짜로 본다. `5`(요일 번호 0–6)나 `5.50`(날짜 모양)은 날짜가 된다. 날짜는 거래 이름보다 앞에 둔다. (근거: 원본 읽기 `src/draft.cc` parse_args, `compare/full/xact`)
- 금액 다음의 `@`/`@@` 는 원본이 비정상 종료(139)한다. 비교 항목에 넣지 않았다. Rust 는 오류 메시지만 낸다.
- 지난 거래를 찾는 방법: 가장 점수가 높은 지난 거래(`lookup.cc` 점수, 30점 이상, 동점이면 최근) → 없으면 정규식. 찾은 거래의 코드·메모·태그(UUID 제외)와 게시물을 가져온다. 게시물을 복사하면 `calculated` 표시도 같이 복사되어, 금액을 적어도 `print` 가 그 금액을 안 보여 줄 수 있다.
- 자동 거래(`=`)는 이 명령에서 아직 적용하지 않는다 (옮긴 코드의 한계, D07).

# 자동 거래 `=` (이번 세션에서 옮김)
- 거래가 균형을 이룬 뒤, 조건에 맞는 게시물마다 틀 게시물을 만든다. 조건은 **한 줄 문자열 하나**로 질의어 해석기에 들어가서 공백이 낱말을 가른다 (`= payee Special`, `= expr amount > $100`, `= /Food/ and not /Cash/`). 명령줄 인자로 넘길 때와 달리 `payee Special` 이 두 낱말이다.
- 이미 자동 거래가 만든 게시물에는 다른 자동 거래가 걸리지 않는다. 단 균형 때문에 갈라진 추가 게시물(`calculated`)은 걸린다.
- 틀 금액이 상품 없는 수(`-1`, `0.2`)면 맞은 게시물 금액에 곱한다 (`$120` → `$-120`). `(식)` 이면 맞은 게시물 범위에서 계산해, 정수나 금액이어야 한다. 금액이 없으면 `Automated transaction's posting has no amount`.
- 거래가 정산·보류 상태면 만든 게시물도 같은 상태. 날짜·보조 날짜가 없으면 맞은 게시물 것을 가진다.
- 머리글 바로 아래의 `;` 줄(태그)은 맞은 게시물과 만든 게시물에 모두 붙고, 틀 게시물 아래의 `;` 줄은 그 틀로 만든 게시물에만 붙는다. 붙을 때 `;` 뒤 글을 **공백 그대로** 이어 쓴다 (`print` 에서 `; :tag:`).
- 조건이 맞지 않으면 아무 것도 안 만든다. `print` 는 자동으로 만든 게시물을 찍지 않는다.
- `assert`/`check`/`expr` 줄: 맞은 게시물마다 평가. `assert` 가 거짓이면 `Transaction assertion failed: 식`. 오류 문맥은 `While applying automated transaction from "…", lines a-b:` + 정의 줄들, `While extending transaction from "…", lines a-b:` + 거래 줄들.
- 못 한 것: 계정 이름의 `$변수`/`%(…)`, `Unknown` 계정 규칙, 만든 뒤 균형 검증, 주기 거래.
