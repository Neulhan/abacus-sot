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
